//! One hardened WebView for one HTML body (ADR-011, SECURITY.md "Message rendering"): no
//! message script ever runs (`enable-javascript-markup` off); the CSP is set at construction;
//! the content filter blocks every remote load until the user allows images; WebKit's
//! prefetch and preconnect features are off, and a second filter blocks pings, DNS prefetch and
//! preconnects whatever the user allowed; links and form submissions are intercepted in
//! Sealwax's isolated world and every navigation is blocked as the backstop; new windows,
//! dialogs, permissions, downloads, the file and colour choosers, fullscreen, printing and
//! authentication are refused; the context menu keeps only copying. Rendering is on the CPU
//! (`hardware-acceleration-policy` NEVER), and the height comes from a ResizeObserver in the
//! isolated world.

use super::engine::{CONTENT_SECURITY_POLICY, Engine};
use crate::webview::{apply_fonts, hardened_settings};
use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::{gdk, glib};
use sealwax_ui_model::theme::WebViewFonts;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use webkit6::prelude::*;
use webkit6::{ContextMenuAction, PolicyDecisionType, javascriptcore};

/// The isolated script world Sealwax's helper scripts run in; page content can't see it.
pub const WORLD: &str = "sealwax";

/// No view grows taller than this; a taller body scrolls inside its view. S2: 16,000 px
/// rendered and scrolled on the CPU path; a 30,000 px CPU-rendered view stalled GTK.
pub const MAX_VIEW_HEIGHT: i32 = 16_000;

/// What a reader view loads between messages.
const BLANK: &str = "<!DOCTYPE html><html><head></head><body></body></html>";

/// Reports the body's height and the width it was measured at, a frame painted at the
/// viewport's height (after the first paint and after each resize, so the reader knows the
/// view has a frame at the height it was given), and the end of the load (images included),
/// each tagged with the load's number (S2). The
/// root's height follows its content (the reader stylesheet's measuring rule), so shrinking
/// content shrinks it too. Content sized in viewport units grows each time the view is resized
/// to fit it: growth that directly follows a height-only resize (the `resize` event runs before
/// ResizeObserver callbacks) may continue only while it converges, each step under three
/// quarters of the previous one and at most ten steps; then the height stops growing and the
/// rest scrolls inside. A width change starts the count again.
const HEIGHT_JS: &str = r#"(() => {
  const load = SEALWAX_LOAD;
  const post = (name, value) => window.webkit.messageHandlers[name].postMessage(value);
  let last = -1;
  let lastWidth = -1;
  let steps = 0;
  let previousStep = Infinity;
  let frozen = false;
  let ticket = 0;
  const frame = () => {
    const mine = ++ticket;
    requestAnimationFrame(() => requestAnimationFrame(() => {
      if (mine === ticket) post('frame', {load, height: window.innerHeight});
    }));
  };
  const measure = () => {
    const root = document.documentElement;
    if (!root) return -1;
    const box = Math.ceil(root.getBoundingClientRect().height);
    // scrollHeight counts in the root's own pixels: a fitted design's zoom scales it to the view's.
    const scroll = Math.ceil(root.scrollHeight * (parseFloat(getComputedStyle(root).zoom) || 1));
    return scroll > window.innerHeight ? Math.max(box, scroll) : box;
  };
  const report = () => {
    const height = measure();
    const width = window.innerWidth;
    if (height < 0 || (frozen && height > last)) return;
    if (height === last && width === lastWidth) return;
    last = height;
    lastWidth = width;
    post('height', {load, height, width});
  };
  let width = window.innerWidth;
  window.addEventListener('resize', () => {
    frame();
    if (window.innerWidth !== width) {
      width = window.innerWidth;
      steps = 0;
      previousStep = Infinity;
      frozen = false;
      return;
    }
    const step = measure() - last;
    if (last < 0 || step <= 0) return;
    steps += 1;
    if (steps > 10 || step >= previousStep * 0.75) frozen = true;
    previousStep = step;
  });
  new ResizeObserver(report).observe(document.documentElement);
  window.sealwaxHeight = report;
  report();
  frame();
  const loaded = () => post('loaded', {load});
  if (document.readyState === 'complete') loaded();
  else window.addEventListener('load', loaded, {once: true});
})();"#;

/// Hands every link activation to Sealwax instead of letting WebKit navigate: WebKit would
/// otherwise connect to a clicked link's host (and send `<a ping>`) before `decide-policy` is
/// asked (S2). Form submissions are cancelled the same way. The link's text goes along for
/// the link-mismatch check (ML-062), and the link under the pointer or the keyboard focus is
/// reported with its box, for the status strip and the warning (nothing is fetched).
const LINKS_JS: &str = r#"(() => {
  const load = SEALWAX_LOAD;
  const find = (target) =>
    target instanceof Element ? target.closest('a[href], area[href], a[*|href]') : null;
  const describe = (link) => {
    const raw = link.getAttribute('href') ?? link.getAttributeNS('http://www.w3.org/1999/xlink', 'href') ?? '';
    let href = raw;
    try { href = new URL(raw, document.baseURI).href; } catch (e) {}
    const text = (link.textContent || '').trim().slice(0, 500);
    return {href, text};
  };
  const follow = (event) => {
    const link = find(event.target);
    if (!link) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    if (event.type === 'auxclick' && event.button !== 1) return;
    window.webkit.messageHandlers.link.postMessage(describe(link));
  };
  let current = null;
  const hover = (link, focused) => {
    if (link === current) return;
    current = link;
    if (!link) {
      window.webkit.messageHandlers.hover.postMessage({load, href: null});
      return;
    }
    const box = link.getBoundingClientRect();
    window.webkit.messageHandlers.hover.postMessage(Object.assign({load, focused: !!focused,
      x: box.left, y: box.top, width: box.width, height: box.height}, describe(link)));
  };
  document.addEventListener('click', follow, true);
  document.addEventListener('auxclick', follow, true);
  document.addEventListener('submit', (event) => event.preventDefault(), true);
  document.addEventListener('mouseover', (event) => hover(find(event.target)), true);
  document.addEventListener('mouseout', (event) => hover(find(event.relatedTarget)), true);
  document.addEventListener('focusin', (event) => hover(find(event.target), true), true);
  document.addEventListener('focusout', (event) => hover(find(event.relatedTarget), true), true);
})();"#;

/// Collapses quoted history behind a "…" toggle (DESIGN.md "HTML mail inside the theme"), only
/// when the page asks for it: the last quote container when no text follows it
/// (`blockquote[type=cite]`, Gmail's, Yahoo's, Thunderbird's prefix with its quote), and
/// Outlook's reply header (`#divRplyFwdMsg`, `#appendonsend`, the "From:" block under a top
/// border) with everything after it. The toggle is Sealwax's own element, handled here;
/// message scripts stay off. The state goes out as `quotes`; the height follows by itself.
const QUOTES_JS: &str = r#"(() => {
  const load = SEALWAX_LOAD;
  const body = document.body;
  const post = (blocks, expanded) =>
    window.webkit.messageHandlers.quotes.postMessage({load, blocks, expanded});
  if (!body) { post(0, false); return; }
  const textBetween = (start, end) => {
    const range = document.createRange();
    if (start) range.setStartAfter(start); else range.setStart(body, 0);
    if (end) range.setEndBefore(end); else range.setEnd(body, body.childNodes.length);
    return range.toString().replace(/[\s\u00a0\u200b-\u200d\ufeff]+/g, '');
  };
  const outermost = (nodes) => nodes.filter((node) => !nodes.some((other) => other !== node && other.contains(node)));
  const following = (node) => {
    const nodes = [node];
    for (let at = node; at && at !== body; at = at.parentNode) {
      for (let next = at.nextSibling; next; next = next.nextSibling) nodes.push(next);
    }
    return nodes;
  };
  const headers = /^\s*\**(from|fra|från|von|de|van|da|od)\s?:/i;
  const marker = document.querySelector('#appendonsend, #divRplyFwdMsg')
    || [...body.querySelectorAll('div[style*="border-top"]')].find((div) => headers.test(div.textContent));
  let group = null;
  if (marker && textBetween(null, marker)) {
    group = following(marker);
  } else {
    const quotes = outermost([...body.querySelectorAll(
      'blockquote[type=cite], .gmail_quote, .yahoo_quoted, .moz-cite-prefix')]);
    const last = quotes[quotes.length - 1];
    if (last && !textBetween(last, null) && textBetween(null, last)) {
      group = [last];
      const prefix = last.classList.contains('moz-cite-prefix') ? null : last.previousElementSibling;
      if (prefix && prefix.classList.contains('moz-cite-prefix')) group.unshift(prefix);
      if (last.classList.contains('moz-cite-prefix')) group.push(...following(last).slice(1));
    }
  }
  if (!group) { post(0, false); return; }
  const hidden = [];
  for (let node of group) {
    if (node.nodeType === Node.TEXT_NODE) {
      if (!node.textContent.trim()) continue;
      const span = document.createElement('span');
      node.parentNode.insertBefore(span, node);
      span.appendChild(node);
      node = span;
    }
    if (node.nodeType !== Node.ELEMENT_NODE) continue;
    hidden.push([node, node.style.getPropertyValue('display'), node.style.getPropertyPriority('display')]);
  }
  if (!hidden.length) { post(0, false); return; }
  const toggle = document.createElement('div');
  toggle.textContent = '…';
  toggle.setAttribute('role', 'button');
  toggle.setAttribute('tabindex', '0');
  toggle.setAttribute('data-sealwax-quote-toggle', '');
  toggle.style.cssText = 'display:inline-block;margin:6px 0;padding:0 8px;border-radius:4px;' +
    'background:rgba(128,128,128,.22);color:inherit;font:bold 13px/20px sans-serif;' +
    'letter-spacing:1px;cursor:pointer;user-select:none';
  hidden[0][0].parentNode.insertBefore(toggle, hidden[0][0]);
  let expanded = true;
  const show = (open) => {
    expanded = open;
    for (const [node, display, priority] of hidden) {
      if (open) node.style.setProperty('display', display, priority);
      else node.style.setProperty('display', 'none', 'important');
    }
    const label = open ? 'Hide quoted text' : 'Show quoted text';
    toggle.setAttribute('aria-expanded', String(open));
    toggle.setAttribute('aria-label', label);
    toggle.title = label;
    post(hidden.length, open);
  };
  toggle.addEventListener('click', (event) => {
    event.preventDefault();
    event.stopPropagation();
    show(!expanded);
  });
  toggle.addEventListener('keydown', (event) => {
    if (event.key !== 'Enter' && event.key !== ' ') return;
    event.preventDefault();
    show(!expanded);
  });
  show(false);
})();"#;

/// Fits a styled body to its own width (DESIGN.md "HTML mail inside the theme"): when its
/// design is a column narrower than the view, such as a newsletter's 600 px table on a coloured
/// wrapper, the space beside the column takes the theme's background (the reader stylesheet's
/// `--sealwax-margins-color`) and the body is clipped to the column, wrappers' backgrounds and
/// borders with it. The column holds every box narrower than its container that shows text or
/// media; centred text beside them must fit within it. A design with other text, an image or a
/// background image across a box as wide as its container fills the view and stays as it is.
/// Only the root's background and the body's clip change, so the layout never moves; the column
/// is found again whenever the root's size changes. With the theme's corner radius
/// (`--sealwax-margins-radius`) the column's corners are rounded like the rest of Sealwax's
/// surfaces, its body clipped to them. The state goes out as `margins`.
const MARGINS_JS: &str = r#"(() => {
  const load = SEALWAX_LOAD;
  const root = document.documentElement;
  const body = document.body;
  const post = (fitted) => window.webkit.messageHandlers.margins.postMessage({load, fitted});
  if (!root || !body) { post(false); return; }
  const LIMIT = 3000;
  const MEDIA = 'img,svg,video,canvas,picture,iframe,object,embed,input,button,textarea,select';
  const blank = /^[\s\u00a0\u034f\u200b-\u200d\u2060\ufeff]*$/;
  const clear = (colour) => colour === 'transparent' || /^rgba\(.*,\s*0\)$/.test(colour);
  const shown = (style) =>
    style.display !== 'none' && style.visibility !== 'hidden' && style.opacity !== '0';
  const px = (style, name) => parseFloat(style.getPropertyValue(name)) || 0;
  const PROPS = ['background-color', 'background-image', 'background-size',
    'background-position', 'background-repeat', 'clip-path'];
  let saved = [];
  const keep = (element) => saved.push([element, PROPS.map((name) =>
    [name, element.style.getPropertyValue(name), element.style.getPropertyPriority(name)])]);
  const restore = () => {
    for (const [element, values] of saved) {
      for (const [name, value, priority] of values) {
        if (value) element.style.setProperty(name, value, priority);
        else element.style.removeProperty(name);
      }
    }
    saved = [];
  };
  const set = (element, name, value) => element.style.setProperty(name, value, 'important');
  const find = () => {
    if (getComputedStyle(root).backgroundImage !== 'none') return null;
    if ((parseFloat(getComputedStyle(root).zoom) || 1) !== 1) return null;
    const width = root.getBoundingClientRect().width;
    let left = Infinity;
    let right = -Infinity;
    const add = (box) => {
      left = Math.min(left, box.left);
      right = Math.max(right, box.right);
    };
    const text = {left: Infinity, right: -Infinity};
    const addText = (box) => {
      text.left = Math.min(text.left, box.left);
      text.right = Math.max(text.right, box.right);
    };
    let clipped = false;
    const stack = [[body, 0, width]];
    let seen = 0;
    while (stack.length) {
      const [element, outerLeft, outerRight] = stack.pop();
      if (++seen > LIMIT) return null;
      const style = getComputedStyle(element);
      if (!shown(style)) continue;
      const box = element.getBoundingClientRect();
      const media = element.matches(MEDIA);
      if (box.width < 3 || box.height < 3) {
        if (!media && style.overflowX === 'visible' && style.overflowY === 'visible') {
          for (const child of element.children) stack.push([child, outerLeft, outerRight]);
        }
        continue;
      }
      const display = style.display;
      let stretched = /^table-(row|row-group|header-group|footer-group)$/.test(display);
      if (display === 'table-cell') {
        stretched = [...element.parentElement.children].every((cell) => cell === element
          || getComputedStyle(cell).display !== 'table-cell'
          || cell.getBoundingClientRect().width < 3);
      } else if (!stretched) {
        const slack = (side) => Math.min(16, Math.max(0, px(style, 'margin-' + side))) + 1.5;
        stretched = box.left <= outerLeft + slack('left')
          && box.right >= outerRight - slack('right');
      }
      if (!stretched) {
        if (media || !blank.test(element.textContent) || element.querySelector(MEDIA)) add(box);
        continue;
      }
      if (element === body) clipped = true;
      if (media || style.backgroundImage !== 'none') return null;
      const centred = /center/.test(style.textAlign);
      const innerLeft = box.left + px(style, 'border-left-width') + px(style, 'padding-left');
      const innerRight = box.right - px(style, 'border-right-width') - px(style, 'padding-right');
      for (const child of element.childNodes) {
        if (child.nodeType === Node.TEXT_NODE) {
          if (blank.test(child.data)) continue;
          if (!centred) return null;
          const range = document.createRange();
          range.selectNodeContents(child);
          addText(range.getBoundingClientRect());
        } else if (child.nodeType === Node.ELEMENT_NODE) {
          const childStyle = getComputedStyle(child);
          if (childStyle.display === 'inline' && shown(childStyle)
            && !blank.test(child.textContent)) {
            const area = child.getBoundingClientRect();
            if (area.width >= 1 && area.height >= 1) {
              if (!centred) return null;
              addText(area);
              continue;
            }
          }
          stack.push([child, innerLeft, innerRight]);
        }
      }
    }
    if (left === Infinity || right - left > width - 48) return null;
    if (text.left < left - 1 || text.right > right + 1) return null;
    return {left: Math.floor(left), right: Math.ceil(right), clipped};
  };
  let fitted = null;
  const run = () => {
    restore();
    let column = null;
    try { column = find(); } catch (error) { column = null; }
    if (column) {
      const rootColour = getComputedStyle(root).backgroundColor;
      const bodyColour = getComputedStyle(body).backgroundColor;
      const canvas = !clear(rootColour) ? rootColour
        : !clear(bodyColour) ? bodyColour
        : window.sealwaxDarkened ? 'var(--sealwax-dark-background)' : 'rgb(255, 255, 255)';
      const rootBox = root.getBoundingClientRect();
      const width = column.right - column.left;
      const x = column.left - rootBox.left;
      const height = Math.max(rootBox.height, root.scrollHeight);
      const radius = Math.min(px(getComputedStyle(root), '--sealwax-margins-radius'),
        width / 2, height / 2);
      const fill = 'linear-gradient(' + canvas + ',' + canvas + ')';
      keep(root);
      set(root, 'background-color', 'var(--sealwax-margins-color, transparent)');
      if (radius > 0) {
        const corner = (centre) => 'radial-gradient(circle at ' + centre + ', transparent '
          + (radius - 0.5) + 'px, var(--sealwax-margins-color) ' + (radius + 0.5) + 'px)';
        const near = x + 'px';
        const far = (x + width - radius) + 'px';
        const bottom = (height - radius) + 'px';
        set(root, 'background-image', [corner('100% 100%'), corner('0 100%'),
          corner('100% 0'), corner('0 0'), fill].join(','));
        const tile = radius + 'px ' + radius + 'px';
        set(root, 'background-size', [tile, tile, tile, tile, width + 'px ' + height + 'px']
          .join(','));
        set(root, 'background-position', [near + ' 0', far + ' 0', near + ' ' + bottom,
          far + ' ' + bottom, near + ' 0'].join(','));
        set(root, 'background-repeat', 'no-repeat');
        const box = body.getBoundingClientRect();
        const l = column.left - box.left;
        const r = column.right - box.left;
        const t = rootBox.top - box.top;
        const b = t + height;
        const arc = (toX, toY) => ' A ' + radius + ' ' + radius + ' 0 0 1 ' + toX + ' ' + toY;
        keep(body);
        set(body, 'clip-path', "path('M " + (l + radius) + ' ' + t + ' H ' + (r - radius)
          + arc(r, t + radius) + ' V ' + (b - radius) + arc(r - radius, b) + ' H ' + (l + radius)
          + arc(l, b - radius) + ' V ' + (t + radius) + arc(l + radius, t) + " Z')");
      } else {
        set(root, 'background-image', fill);
        set(root, 'background-size', width + 'px 100%');
        set(root, 'background-position', x + 'px 0');
        set(root, 'background-repeat', 'repeat-y');
        if (column.clipped) {
          const box = body.getBoundingClientRect();
          const from = (column.left - box.left) + 'px';
          const to = (column.right - box.left) + 'px';
          keep(body);
          set(body, 'clip-path', 'polygon(' + from + ' -100000px, ' + to + ' -100000px, '
            + to + ' calc(100% + 100000px), ' + from + ' calc(100% + 100000px))');
        }
      }
    }
    if (fitted !== !!column) {
      fitted = !!column;
      post(fitted);
    }
  };
  window.sealwaxMargins = {restore, run};
  run();
  new ResizeObserver(run).observe(root);
  window.addEventListener('load', run, {once: true});
})();"#;

/// Fits a design wider than the view to the view's width (issue #60, the owner's word of
/// 2026-12-08): a newsletter laid out at a fixed 680 px in a 580 px reader shows whole, at 85%.
/// The design's least width is measured with the root at no width and no zoom, so a fixed
/// table counts and a fluid one doesn't, then put back before anything paints. Above it, the
/// root's CSS `zoom` scales the page to the view's width. WebKit then reports boxes and link
/// positions in the view's pixels but the root's scroll and client sizes in its own, so the
/// fit keys on the window's width and the height script scales the root's scrollHeight.
/// Below [`FIT_FLOOR`] the text would be too small to read: the page stays at that size and
/// scrolls sideways inside its view. The fit is found again when the view's width changes and
/// once the images are in, and a new zoom has the height and margin scripts look again, since
/// no ResizeObserver sees it. The zoom goes out as `fit`, for the log.
const FIT_JS: &str = r#"(() => {
  const load = SEALWAX_LOAD;
  const root = document.documentElement;
  const body = document.body;
  const post = (zoom) => window.webkit.messageHandlers.fit.postMessage({load, zoom});
  if (!root || !body) { post(1); return; }
  const FLOOR = SEALWAX_FIT_FLOOR;
  const style = root.style;
  const zoom = [style.getPropertyValue('zoom'), style.getPropertyPriority('zoom')];
  const width = [style.getPropertyValue('width'), style.getPropertyPriority('width')];
  const put = (name, [value, priority]) => {
    if (value) style.setProperty(name, value, priority);
    else style.removeProperty(name);
  };
  const least = () => {
    style.setProperty('zoom', '1', 'important');
    style.setProperty('width', '0px', 'important');
    const measured = Math.max(root.scrollWidth, body.scrollWidth);
    put('width', width);
    return measured;
  };
  let view = -1;
  let shown = -1;
  const fit = (again) => {
    // The view's width in its own pixels: the root's clientWidth follows the zoom in quirks mode.
    const now = window.innerWidth;
    if (now === view && !again) return;
    view = now;
    let wanted = 1;
    try {
      const design = least();
      if (now > 0 && design > now + 1) wanted = Math.max(FLOOR, now / design);
    } catch (error) {
      wanted = 1;
    }
    if (wanted < 1) style.setProperty('zoom', String(wanted), 'important');
    else put('zoom', zoom);
    if (wanted !== shown) {
      shown = wanted;
      post(wanted);
      // A new zoom leaves the root's own size as it was: no ResizeObserver sees it.
      if (window.sealwaxMargins) window.sealwaxMargins.run();
      if (window.sealwaxHeight) window.sealwaxHeight();
    }
  };
  fit(true);
  window.addEventListener('resize', () => fit(false));
  window.addEventListener('load', () => fit(true), {once: true});
})();"#;

/// The least a design is scaled to fit the view (see `FIT_JS`); a design that needs more
/// scrolls sideways inside its view.
const FIT_FLOOR: f64 = 0.6;

/// Turns a styled body's colours dark (issue #27, `dark_styled_mail` under a dark theme): the
/// reader stylesheet gives the theme's background and text (`--sealwax-dark-background`,
/// `--sealwax-dark-text`); without them the body stays as designed. Light backgrounds go dark
/// (white to the theme's background), dark text and borders go light (black to the theme's
/// text), hues kept and near-greys tinted like the theme, in OKLab; text keeps a lightness gap
/// to the background behind it. Images and SVG keep their design, as do background images
/// (the colour under one is mapped like any other). Every element's computed colours are read before any is
/// changed, then set inline (`!important`), saved to be put back; the layout never moves.
/// A message with dark-mode rules of its own keeps its own design, as does one with more than
/// 20,000 elements. When the desktop is dark and a message declares both `color-scheme` with
/// `dark` and `@media (prefers-color-scheme: dark)` rules, `data-sealwax-dark-canvas` lifts the
/// paper stylesheet's light lock on `:root` so the message's own `color-scheme` and default text
/// apply, and an unpainted canvas gets the theme's background so light text doesn't vanish on
/// white; other skipped bodies that paint no background still get the white page they were
/// designed on. `window.sealwaxDark` runs it again (a theme change), around the margins script,
/// which reads the colours it leaves. `window.sealwaxDarkened` tells whether the body was
/// recoloured, and `window.sealwaxDark.undo` shows the design as it came, until the next run
/// (both for the self-test).
const DARK_JS: &str = r#"(() => {
  const root = document.documentElement;
  const body = document.body;
  if (!root || !body) return;
  const LIMIT = 20000;
  const SKIP = 'img,svg,video,canvas,picture,iframe,object,embed';
  const SIDES = ['top', 'right', 'bottom', 'left'];
  const PROPS = ['color', 'background-color', 'color-scheme']
    .concat(SIDES.map((side) => 'border-' + side + '-color'));
  let saved = [];
  const keep = (element) => saved.push([element, PROPS.map((name) =>
    [name, element.style.getPropertyValue(name), element.style.getPropertyPriority(name)])]);
  const restore = () => {
    root.removeAttribute('data-sealwax-dark-canvas');
    for (const [element, values] of saved) {
      for (const [name, value, priority] of values) {
        if (value) element.style.setProperty(name, value, priority);
        else element.style.removeProperty(name);
      }
    }
    saved = [];
  };
  const parse = (text) => {
    text = (text || '').trim();
    let match = /^#([0-9a-f]{6})$/i.exec(text);
    if (match) {
      const n = parseInt(match[1], 16);
      return [n >> 16, (n >> 8) & 255, n & 255, 1];
    }
    match = /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)\s*(?:[,/]\s*([\d.]+)(%?))?\s*\)$/.exec(text);
    if (!match) return null;
    const alpha = match[4] === undefined ? 1 : parseFloat(match[4]) / (match[5] ? 100 : 1);
    return [+match[1], +match[2], +match[3], alpha];
  };
  const linear = (c) => {
    c /= 255;
    return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  };
  const encode = (c) => {
    c = c <= 0.0031308 ? 12.92 * c : 1.055 * Math.pow(c, 1 / 2.4) - 0.055;
    return Math.round(Math.min(1, Math.max(0, c)) * 255);
  };
  const lab = (rgba) => {
    if (!rgba) return null;
    const [r, g, b] = rgba.slice(0, 3).map(linear);
    const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
    const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
    const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    return {
      L: 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
      a: 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
      b: 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
      alpha: rgba[3],
    };
  };
  const css = (c) => {
    const l = Math.pow(c.L + 0.3963377774 * c.a + 0.2158037573 * c.b, 3);
    const m = Math.pow(c.L - 0.1055613458 * c.a - 0.0638541728 * c.b, 3);
    const s = Math.pow(c.L - 0.0894841775 * c.a - 1.291485548 * c.b, 3);
    const r = encode(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s);
    const g = encode(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s);
    const b = encode(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s);
    return 'rgba(' + r + ', ' + g + ', ' + b + ', ' + c.alpha + ')';
  };
  const tinted = (c, L, toward, scale) => {
    const weight = Math.min(1, Math.hypot(c.a, c.b) / 0.05);
    return {
      L,
      a: toward.a * (1 - weight) + c.a * scale * weight,
      b: toward.b * (1 - weight) + c.b * scale * weight,
      alpha: c.alpha,
    };
  };
  const hasDarkToken = (value) => /(?:^|[\s,])dark(?=$|[\s,])/i.test(value || '');
  const ownDark = () => {
    const active = (media) => !media || !media.mediaText || window.matchMedia(media.mediaText).matches;
    const isDark = (media) => media && /prefers-color-scheme\s*:\s*dark/i.test(media.mediaText)
      && window.matchMedia(media.mediaText).matches;
    const scan = (rules) => {
      for (const rule of rules) {
        if (isDark(rule.media)) return true;
        if (rule.cssRules && active(rule.media) && scan(rule.cssRules)) return true;
      }
      return false;
    };
    for (const sheet of document.styleSheets) {
      if (isDark(sheet.media)) return true;
      if (!active(sheet.media)) continue;
      let rules = null;
      try { rules = sheet.cssRules; } catch (error) { rules = null; }
      if (rules && scan(rules)) return true;
    }
    return false;
  };
  const darkScheme = () => {
    root.setAttribute('data-sealwax-dark-canvas', '');
    const rootScheme = getComputedStyle(root).colorScheme;
    const bodyScheme = getComputedStyle(body).colorScheme;
    root.removeAttribute('data-sealwax-dark-canvas');
    if (hasDarkToken(rootScheme)) return 'root';
    if (!rootScheme || rootScheme === 'normal') {
      for (const meta of document.querySelectorAll('meta[name="color-scheme" i]')) {
        if (hasDarkToken(meta.getAttribute('content'))) return 'root';
      }
    }
    return hasDarkToken(bodyScheme) ? 'body' : null;
  };
  const set = (element, name, value) => element.style.setProperty(name, value, 'important');
  const painted = (c) => c && c.alpha > 0;
  const darken = () => {
    const style = getComputedStyle(root);
    const theme = {
      bg: lab(parse(style.getPropertyValue('--sealwax-dark-background'))),
      fg: lab(parse(style.getPropertyValue('--sealwax-dark-text'))),
    };
    if (!theme.bg || !theme.fg) return null;
    const elements = [root, ...root.querySelectorAll('body, body *')];
    if (elements.length > LIMIT || ownDark()) return false;
    const top = Math.max(theme.bg.L + 0.04, 0.42);
    const background = (c) => {
      if (c.L < 0.5) return null;
      const L = theme.bg.L + (1 - c.L) / 0.5 * (top - theme.bg.L);
      return tinted(c, L, theme.bg, L / c.L);
    };
    const light = Math.max(theme.fg.L, 0.75);
    const text = (c, under) => {
      let mapped = c.L > 0.62 ? null : tinted(c, light - c.L / 0.62 * (light - 0.7), theme.fg, 1);
      const L = mapped ? mapped.L : c.L;
      if (under < 0.6 && L < under + 0.4) {
        mapped = Object.assign({}, mapped || c, {L: Math.min(0.97, under + 0.4)});
      }
      return mapped;
    };
    const line = (c) => c.L >= 0.5 ? tinted(c, theme.bg.L + 0.1 + (1 - c.L) * 0.4, theme.bg, 0.6)
      : c.L < 0.35 ? tinted(c, 0.5, theme.fg, 1) : null;
    const read = elements.map((element) => {
      const computed = getComputedStyle(element);
      const borders = SIDES.map((side) =>
        parseFloat(computed.getPropertyValue('border-' + side + '-width')) > 0
          && !/^(none|hidden)$/.test(computed.getPropertyValue('border-' + side + '-style'))
          ? lab(parse(computed.getPropertyValue('border-' + side + '-color'))) : null);
      return {
        element,
        color: lab(parse(computed.color)),
        background: lab(parse(computed.backgroundColor)),
        borders,
        media: element.matches(SKIP),
      };
    });
    const info = new Map(read.map((entry) => [entry.element, entry]));
    const rootEntry = read[0];
    const bodyEntry = info.get(body);
    const canvas = painted(rootEntry.background) ? rootEntry.background
      : bodyEntry && painted(bodyEntry.background) ? bodyEntry.background : null;
    const darkCanvas = canvas ? (background(canvas) || canvas).L : theme.bg.L;
    for (const entry of read) {
      const parent = entry.element === root ? null : info.get(entry.element.parentElement);
      if (parent && parent.skipped) {
        entry.skipped = true;
        continue;
      }
      if (entry.media) {
        entry.skipped = true;
        continue;
      }
      keep(entry.element);
      let under = parent ? parent.under : darkCanvas;
      if (painted(entry.background)) {
        const mapped = background(entry.background);
        if (mapped) set(entry.element, 'background-color', css(mapped));
        if (entry.background.alpha >= 0.5) under = (mapped || entry.background).L;
      }
      entry.under = under;
      if (entry.color) {
        const mapped = text(entry.color, under);
        if (mapped) set(entry.element, 'color', css(mapped));
      }
      SIDES.forEach((side, index) => {
        const border = entry.borders[index];
        const mapped = border && painted(border) ? line(border) : null;
        if (mapped) set(entry.element, 'border-' + side + '-color', css(mapped));
      });
    }
    return true;
  };
  const unpainted = () =>
    !painted(lab(parse(getComputedStyle(root).backgroundColor)))
    && !painted(lab(parse(getComputedStyle(body).backgroundColor)));
  const run = () => {
    const margins = window.sealwaxMargins;
    if (margins) margins.restore();
    restore();
    const scheme = window.matchMedia('(prefers-color-scheme: dark)').matches && ownDark()
      ? darkScheme() : null;
    let dark = null;
    if (scheme) {
      root.setAttribute('data-sealwax-dark-canvas', '');
      if (unpainted()) {
        keep(root);
        if (scheme === 'body') set(root, 'color-scheme', 'dark');
        set(root, 'background-color', 'var(--sealwax-margins-color)');
      }
    } else {
      try { dark = darken(); } catch (error) { restore(); dark = false; }
      if (dark === false && unpainted()) {
        keep(root);
        set(root, 'background-color', 'rgb(255, 255, 255)');
      }
    }
    window.sealwaxDarkened = dark === true;
    if (margins) margins.run();
  };
  run.undo = () => {
    if (window.sealwaxMargins) window.sealwaxMargins.restore();
    restore();
  };
  const darkQuery = window.matchMedia('(prefers-color-scheme: dark)');
  if (darkQuery.addEventListener) darkQuery.addEventListener('change', run);
  window.sealwaxDark = run;
  run();
})();"#;

/// A link the user activated in a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// The target, resolved against the document (`about:blank`): relative links stay unusable.
    pub uri: String,
    /// The link's text, at most 500 characters. Message content: never log it.
    pub text: String,
}

/// The link under the pointer or the keyboard focus, and its box in the view's coordinates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hover {
    pub link: Link,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// The keyboard focus is on the link, not the pointer.
    pub focused: bool,
}

/// Something a message tried and the view refused; counted, never logged with its URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Refused {
    Navigation,
    NewWindow,
    Dialog,
    Permission,
    Download,
    FileChooser,
    ColorChooser,
    Fullscreen,
    Print,
    Notification,
    Authentication,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ViewEvent {
    /// The body's height in px (capped) and the viewport width it was measured at.
    Height {
        height: i32,
        width: i32,
    },
    /// WebKit rendered a frame of the document with a viewport this tall (px): after its
    /// first paint, and after each resize.
    Frame { height: i32 },
    /// The document's `load` event: its images, `cid:` parts included, are in.
    Loaded,
    Finished,
    Failed,
    Link(Link),
    /// The pointer or the focus entered a link (`Some`) or left the links (`None`).
    Hover(Option<Hover>),
    /// The quoted history found and collapsed (`blocks` hidden nodes, 0 when there was none),
    /// and whether the user expanded it.
    Quotes {
        blocks: u32,
        expanded: bool,
    },
    /// A styled body's column sits on the theme's background (`true`), or the body fills the
    /// view as designed; sent with the first look and whenever it changes.
    Margins(bool),
    Refused(Refused),
    /// The web process ended; the view shows nothing until it loads again.
    Crashed,
    /// A resource load started (its URI); only the hostile suite listens.
    Resource(String),
}

type Handler = Rc<dyn Fn(&ViewEvent)>;

#[derive(Default)]
struct State {
    /// `load_html` calls whose navigation decision hasn't come yet: those `about:blank`
    /// navigations are Sealwax's own; every other navigation is refused.
    expected: Cell<u32>,
    /// The current load; height and frame reports from an earlier document carry another.
    load: Cell<u64>,
    /// The current load committed: resource events belong to it.
    committed: Cell<bool>,
    /// Loads collapse the quoted history behind "…" (the page's choice per body).
    collapse_quotes: Cell<bool>,
    /// Loads fit a styled body's margins to its column (the page's choice per body).
    fit_margins: Cell<bool>,
    /// Loads fit a design wider than the view to its width (the reader's bodies; not a print
    /// document).
    fit_width: Cell<bool>,
    handler: RefCell<Option<Handler>>,
    height: Cell<i32>,
}

impl State {
    fn emit(&self, event: ViewEvent) {
        let handler = self.handler.borrow().clone();
        if let Some(handler) = handler {
            handler(&event);
        }
    }
}

#[derive(Clone)]
pub(super) struct MessageView {
    view: webkit6::WebView,
    ucm: webkit6::UserContentManager,
    /// The engine's pings filter, on in every load.
    pings: webkit6::UserContentFilter,
    state: Rc<State>,
}

impl MessageView {
    pub(super) fn new(
        engine: &Engine,
        fonts: &WebViewFonts,
        related: Option<&webkit6::WebView>,
        pings: webkit6::UserContentFilter,
    ) -> Self {
        let ucm = webkit6::UserContentManager::new();
        for name in [
            "height", "frame", "loaded", "link", "hover", "quotes", "margins", "fit",
        ] {
            ucm.register_script_message_handler(name, Some(WORLD));
        }
        let settings = hardened_settings(fonts);
        let builder = webkit6::WebView::builder()
            .user_content_manager(&ucm)
            .settings(&settings)
            .default_content_security_policy(CONTENT_SECURITY_POLICY)
            .vexpand(false)
            .height_request(1);
        let builder = match related {
            Some(root) => builder.related_view(root),
            None => builder
                .web_context(engine.context())
                .network_session(engine.session()),
        };
        let view = builder.build();
        view.set_valign(gtk::Align::Start);
        view.add_css_class("sw-reader-web-view");
        view.update_property(&[gtk::accessible::Property::Label(&tr!("reader-body-label"))]);
        crate::accessibility::keep_focus_off_key_bindings(&view);
        let this = Self {
            view,
            ucm,
            pings,
            state: Rc::default(),
        };
        this.connect();
        this
    }

    pub(super) fn web_view(&self) -> &webkit6::WebView {
        &self.view
    }

    pub(super) fn page_id(&self) -> u64 {
        self.view.page_id()
    }

    /// The last height applied, in px.
    pub(super) fn height(&self) -> i32 {
        self.state.height.get()
    }

    /// Where this view's events go until [`MessageView::blank`].
    pub(super) fn set_handler(&self, handler: impl Fn(&ViewEvent) + 'static) {
        self.state.handler.replace(Some(Rc::new(handler)));
    }

    pub(super) fn set_fonts(&self, fonts: &WebViewFonts) {
        if let Some(settings) = WebViewExt::settings(&self.view) {
            apply_fonts(&settings, fonts);
        }
    }

    /// Loads one body. `filter` is the compiled content filter: with it, nothing remote loads;
    /// without it (the user allowed images for this message) the CSP still admits only https
    /// images, and the pings filter still blocks pings, DNS prefetch and preconnects. The view
    /// keeps its height until the new body reports one.
    pub(super) fn load(
        &self,
        html: &str,
        css: &str,
        background: &gdk::RGBA,
        filter: Option<&webkit6::UserContentFilter>,
    ) {
        self.view.stop_loading();
        self.set_filter(filter);
        self.set_style(css, background);
        self.start(html);
    }

    /// Whether the next loads collapse the quoted history behind "…": the page sets it for a
    /// message that repeats an earlier one of the shown conversation. Off for a blank view.
    pub(super) fn set_collapse_quotes(&self, collapse: bool) {
        self.state.collapse_quotes.set(collapse);
    }

    /// Whether the next loads fit a styled body's margins to its column: the page sets it for
    /// paper bodies. Off for a blank view.
    pub(super) fn set_fit_margins(&self, fit: bool) {
        self.state.fit_margins.set(fit);
    }

    /// Whether the next loads fit a design wider than the view to its width: the reader sets
    /// it for every body it shows. Off for a blank view, so a print document keeps its size.
    pub(super) fn set_fit_width(&self, fit: bool) {
        self.state.fit_width.set(fit);
    }

    /// A new load: fresh helper scripts that tag their reports with its number, and one
    /// navigation decision expected for it.
    fn start(&self, html: &str) {
        let load = self.state.load.get() + 1;
        self.state.load.set(load);
        self.state.committed.set(false);
        self.ucm.remove_all_scripts();
        let tagged = |script: &str| script.replace("SEALWAX_LOAD", &load.to_string());
        let mut scripts = Vec::new();
        if self.state.fit_margins.get() {
            scripts.push(DARK_JS.to_owned());
            scripts.push(tagged(MARGINS_JS));
        }
        if self.state.fit_width.get() {
            scripts.push(tagged(FIT_JS).replace("SEALWAX_FIT_FLOOR", &FIT_FLOOR.to_string()));
        }
        scripts.extend([tagged(HEIGHT_JS), tagged(LINKS_JS)]);
        if self.state.collapse_quotes.get() {
            scripts.push(tagged(QUOTES_JS));
        }
        for source in &scripts {
            self.ucm.add_script(&webkit6::UserScript::for_world(
                source,
                webkit6::UserContentInjectedFrames::TopFrame,
                webkit6::UserScriptInjectionTime::End,
                WORLD,
                &[],
                &[],
            ));
        }
        self.state.expected.set(self.state.expected.get() + 1);
        self.view.load_html(html, None);
    }

    /// Replaces the user stylesheet and the background; WebKit restyles the loaded document
    /// in place.
    pub(super) fn set_style(&self, css: &str, background: &gdk::RGBA) {
        self.ucm.remove_all_style_sheets();
        self.ucm.add_style_sheet(&webkit6::UserStyleSheet::new(
            css,
            webkit6::UserContentInjectedFrames::AllFrames,
            webkit6::UserStyleLevel::User,
            &[],
            &[],
        ));
        self.view.set_background_color(background);
    }

    /// After [`MessageView::set_style`]: a styled body's colours follow the new stylesheet,
    /// dark or as designed (`DARK_JS`), and its margins after them.
    pub(super) fn restyled(&self) {
        if !self.state.fit_margins.get() {
            return;
        }
        let view = self.clone();
        glib::spawn_future_local(async move {
            if let Err(error) = view
                .eval("if (window.sealwaxDark) window.sealwaxDark();")
                .await
            {
                tracing::debug!(%error, "reader: a styled body didn't take the new colours");
            }
        });
    }

    /// Forgets the message: no handler, a blank page, the content filter back on, no
    /// stylesheet, unparented.
    pub(super) fn blank(&self, filter: Option<&webkit6::UserContentFilter>) {
        self.state.handler.replace(None);
        self.state.collapse_quotes.set(false);
        self.state.fit_margins.set(false);
        self.state.fit_width.set(false);
        if self.view.parent().is_some() {
            self.view.unparent();
        }
        self.view.stop_loading();
        self.ucm.remove_all_style_sheets();
        self.set_filter(filter);
        self.state.height.set(1);
        self.view.set_size_request(-1, 1);
        self.start(BLANK);
    }

    /// The pings filter, and `filter` when given.
    fn set_filter(&self, filter: Option<&webkit6::UserContentFilter>) {
        self.ucm.remove_all_filters();
        self.ucm.add_filter(&self.pings);
        if let Some(filter) = filter {
            self.ucm.add_filter(filter);
        }
    }

    pub(super) fn destroy(self) {
        self.state.handler.replace(None);
        if self.view.parent().is_some() {
            self.view.unparent();
        }
        self.view.stop_loading();
    }

    /// Runs `body` (a function body) in Sealwax's isolated world.
    pub(super) async fn eval(&self, body: &str) -> Result<javascriptcore::Value, glib::Error> {
        self.view
            .call_async_javascript_function_future(body, None, Some(WORLD), None)
            .await
    }

    fn connect(&self) {
        let state = &self.state;
        self.ucm.connect_script_message_received(
            Some("height"),
            glib::clone!(
                #[weak(rename_to = view)]
                self.view,
                #[strong]
                state,
                move |_, value| {
                    let number = |name: &str| {
                        value
                            .object_get_property(name)
                            .map_or(-1.0, |value| value.to_double())
                    };
                    if number("load") != state.load.get() as f64 {
                        return;
                    }
                    let number = |name: &str| number(name) as i32;
                    let height = number("height").clamp(1, MAX_VIEW_HEIGHT);
                    let width = number("width");
                    state.height.set(height);
                    view.set_size_request(-1, height);
                    state.emit(ViewEvent::Height { height, width });
                }
            ),
        );
        for name in ["frame", "loaded"] {
            self.ucm.connect_script_message_received(
                Some(name),
                glib::clone!(
                    #[strong]
                    state,
                    move |_, value| {
                        let number = |name: &str| {
                            value
                                .object_get_property(name)
                                .map_or(-1.0, |value| value.to_double())
                        };
                        if number("load") != state.load.get() as f64 {
                            return;
                        }
                        state.emit(if name == "frame" {
                            ViewEvent::Frame {
                                height: number("height") as i32,
                            }
                        } else {
                            ViewEvent::Loaded
                        });
                    }
                ),
            );
        }
        self.ucm.connect_script_message_received(
            Some("link"),
            glib::clone!(
                #[strong]
                state,
                move |_, value| {
                    let text = |name: &str| {
                        value
                            .object_get_property(name)
                            .filter(|value| value.is_string())
                            .map(|value| value.to_str().to_string())
                            .unwrap_or_default()
                    };
                    state.emit(ViewEvent::Link(Link {
                        uri: text("href"),
                        text: text("text"),
                    }));
                }
            ),
        );
        self.ucm.connect_script_message_received(
            Some("hover"),
            glib::clone!(
                #[strong]
                state,
                move |_, value| {
                    let number = |name: &str| {
                        value
                            .object_get_property(name)
                            .map_or(-1.0, |value| value.to_double())
                    };
                    if number("load") != state.load.get() as f64 {
                        return;
                    }
                    let href = value
                        .object_get_property("href")
                        .filter(|value| value.is_string())
                        .map(|value| value.to_str().to_string());
                    let hover = href.map(|uri| Hover {
                        link: Link {
                            uri,
                            text: value
                                .object_get_property("text")
                                .filter(|value| value.is_string())
                                .map(|value| value.to_str().to_string())
                                .unwrap_or_default(),
                        },
                        x: number("x").round() as i32,
                        y: number("y").round() as i32,
                        width: number("width").round().max(0.0) as i32,
                        height: number("height").round().max(0.0) as i32,
                        focused: value
                            .object_get_property("focused")
                            .is_some_and(|value| value.to_boolean()),
                    });
                    state.emit(ViewEvent::Hover(hover));
                }
            ),
        );
        self.ucm.connect_script_message_received(
            Some("quotes"),
            glib::clone!(
                #[strong]
                state,
                move |_, value| {
                    let number = |name: &str| {
                        value
                            .object_get_property(name)
                            .map_or(-1.0, |value| value.to_double())
                    };
                    if number("load") != state.load.get() as f64 {
                        return;
                    }
                    let expanded = value
                        .object_get_property("expanded")
                        .is_some_and(|value| value.to_boolean());
                    state.emit(ViewEvent::Quotes {
                        blocks: number("blocks").max(0.0) as u32,
                        expanded,
                    });
                }
            ),
        );
        self.ucm.connect_script_message_received(
            Some("margins"),
            glib::clone!(
                #[strong]
                state,
                move |_, value| {
                    let load = value
                        .object_get_property("load")
                        .map_or(-1.0, |value| value.to_double());
                    if load != state.load.get() as f64 {
                        return;
                    }
                    let fitted = value
                        .object_get_property("fitted")
                        .is_some_and(|value| value.to_boolean());
                    state.emit(ViewEvent::Margins(fitted));
                }
            ),
        );
        self.ucm.connect_script_message_received(
            Some("fit"),
            glib::clone!(
                #[strong]
                state,
                move |_, value| {
                    let number = |name: &str| {
                        value
                            .object_get_property(name)
                            .map_or(-1.0, |value| value.to_double())
                    };
                    if number("load") != state.load.get() as f64 {
                        return;
                    }
                    tracing::debug!(zoom = number("zoom"), "reader: a design fitted to the view");
                }
            ),
        );
        self.view.connect_load_changed(glib::clone!(
            #[strong]
            state,
            move |_, event| match event {
                webkit6::LoadEvent::Committed => state.committed.set(true),
                webkit6::LoadEvent::Finished if state.committed.get() => {
                    state.emit(ViewEvent::Finished);
                }
                _ => {}
            }
        ));
        self.view.connect_load_failed(glib::clone!(
            #[strong]
            state,
            move |_, _, _, error| {
                if !error.matches(webkit6::NetworkError::Cancelled) {
                    tracing::debug!("reader: a load failed");
                    state.emit(ViewEvent::Failed);
                }
                true
            }
        ));
        self.view
            .connect_load_failed_with_tls_errors(|_, _, _, _| true);
        self.view.connect_decide_policy(glib::clone!(
            #[strong]
            state,
            move |_, decision, kind| {
                decide(decision, kind, &state);
                true
            }
        ));
        self.view.connect_create(glib::clone!(
            #[strong]
            state,
            move |_, _| {
                state.emit(ViewEvent::Refused(Refused::NewWindow));
                None
            }
        ));
        self.view.connect_script_dialog(glib::clone!(
            #[strong]
            state,
            move |_, _| {
                state.emit(ViewEvent::Refused(Refused::Dialog));
                true
            }
        ));
        self.view.connect_permission_request(glib::clone!(
            #[strong]
            state,
            move |_, request| {
                request.deny();
                state.emit(ViewEvent::Refused(Refused::Permission));
                true
            }
        ));
        self.view.connect_query_permission_state(|_, query| {
            query.finish(webkit6::PermissionState::Denied);
            true
        });
        self.view.connect_run_file_chooser(glib::clone!(
            #[strong]
            state,
            move |_, request| {
                request.cancel();
                state.emit(ViewEvent::Refused(Refused::FileChooser));
                true
            }
        ));
        self.view.connect_run_color_chooser(glib::clone!(
            #[strong]
            state,
            move |_, request| {
                request.cancel();
                state.emit(ViewEvent::Refused(Refused::ColorChooser));
                true
            }
        ));
        self.view.connect_enter_fullscreen(glib::clone!(
            #[strong]
            state,
            move |_| {
                state.emit(ViewEvent::Refused(Refused::Fullscreen));
                true
            }
        ));
        self.view.connect_print(glib::clone!(
            #[strong]
            state,
            move |_, _| {
                state.emit(ViewEvent::Refused(Refused::Print));
                true
            }
        ));
        self.view.connect_show_notification(glib::clone!(
            #[strong]
            state,
            move |_, _| {
                state.emit(ViewEvent::Refused(Refused::Notification));
                true
            }
        ));
        self.view.connect_authenticate(glib::clone!(
            #[strong]
            state,
            move |_, request| {
                request.cancel();
                state.emit(ViewEvent::Refused(Refused::Authentication));
                true
            }
        ));
        self.view.connect_context_menu(|_, menu, _| {
            for item in menu.items() {
                if !keep_in_context_menu(item.stock_action()) {
                    menu.remove(&item);
                }
            }
            menu.n_items() == 0
        });
        self.view.connect_resource_load_started(glib::clone!(
            #[strong]
            state,
            move |_, _, request| {
                if state.committed.get() {
                    let uri = request.uri().map(String::from).unwrap_or_default();
                    state.emit(ViewEvent::Resource(uri));
                }
            }
        ));
        self.view.connect_web_process_terminated(glib::clone!(
            #[strong]
            state,
            move |_, reason| {
                tracing::warn!(?reason, "reader: the web process ended");
                state.emit(ViewEvent::Crashed);
            }
        ));
    }
}

/// Copying stays; everything that would open, download, reload or navigate goes. The
/// inspector stays in debug builds.
fn keep_in_context_menu(action: ContextMenuAction) -> bool {
    matches!(
        action,
        ContextMenuAction::Copy
            | ContextMenuAction::CopyLinkToClipboard
            | ContextMenuAction::CopyImageToClipboard
            | ContextMenuAction::SelectAll
    ) || (action == ContextMenuAction::InspectElement && cfg!(debug_assertions))
}

fn decide(decision: &webkit6::PolicyDecision, kind: PolicyDecisionType, state: &State) {
    match kind {
        PolicyDecisionType::NavigationAction => {
            let expected = state.expected.get();
            let ours = expected > 0
                && decision
                    .downcast_ref::<webkit6::NavigationPolicyDecision>()
                    .and_then(|decision| decision.navigation_action())
                    .and_then(|action| action.request())
                    .and_then(|request| request.uri())
                    .is_some_and(|uri| uri == "about:blank");
            if ours {
                state.expected.set(expected - 1);
                decision.use_();
            } else {
                state.emit(ViewEvent::Refused(Refused::Navigation));
                decision.ignore();
            }
        }
        PolicyDecisionType::Response => {
            let displayable = decision
                .downcast_ref::<webkit6::ResponsePolicyDecision>()
                .is_some_and(|response| response.is_mime_type_supported());
            if displayable {
                decision.use_();
            } else {
                state.emit(ViewEvent::Refused(Refused::Download));
                decision.ignore();
            }
        }
        _ => {
            state.emit(ViewEvent::Refused(Refused::NewWindow));
            decision.ignore();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Isolated-world scripts aren't bound by the page's CSP, and a view whose images the user
    /// allowed loads without the content filter, so the reader's helpers load nothing at all
    /// (SECURITY.md "Message rendering", ML-093).
    #[test]
    fn helper_scripts_load_nothing() {
        for script in [HEIGHT_JS, LINKS_JS, QUOTES_JS, MARGINS_JS, DARK_JS, FIT_JS] {
            for call in [
                "fetch",
                "XMLHttpRequest",
                "Image(",
                "src",
                "url(",
                "import(",
                "sendBeacon",
                "WebSocket",
                "EventSource",
                "location",
                "window.open",
                "innerHTML",
                "outerHTML",
                "insertAdjacentHTML",
            ] {
                assert!(!script.contains(call), "{call}");
            }
        }
    }

    /// The margins take the colour the paper stylesheet sets, and the column its radius.
    #[test]
    fn margins_take_the_stylesheet_colour_and_radius() {
        use sealwax_ui_model::theme::{MARGINS_COLOR, MARGINS_RADIUS};
        assert!(MARGINS_JS.contains(&format!("var({MARGINS_COLOR}, transparent)")));
        assert!(MARGINS_JS.contains(&format!("'{MARGINS_RADIUS}'")));
    }

    /// The dark script reads the colours the paper stylesheet sets, and the margins beside a
    /// dark column take the dark background.
    #[test]
    fn dark_colours_come_from_the_stylesheet() {
        use sealwax_ui_model::theme::{DARK_BACKGROUND, DARK_CANVAS_ATTR, DARK_TEXT, MARGINS_COLOR};
        assert!(DARK_JS.contains(&format!("getPropertyValue('{DARK_BACKGROUND}')")));
        assert!(DARK_JS.contains(&format!("getPropertyValue('{DARK_TEXT}')")));
        assert!(DARK_JS.contains(&format!("'{DARK_CANVAS_ATTR}'")));
        assert!(DARK_JS.contains(&format!("'var({MARGINS_COLOR})'")));
        assert!(MARGINS_JS.contains(&format!("'var({DARK_BACKGROUND})'")));
    }
}
