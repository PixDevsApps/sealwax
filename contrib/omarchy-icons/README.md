# Sealwax's icon for Omarchy's icon sets

Omarchy can draw app icons in the current theme's colours: `omarchy icons set` picks
*Papercraft* (the default), *Arcade* or *Original*, and every theme switch redraws the set's
icons ([issue #51](https://github.com/PixDevsApps/sealwax/issues/51)). These two templates add
Sealwax to the drawn sets: its wax seal with the @, in each set's own style.

| Set | File |
| --- | --- |
| Papercraft | [`papercraft/io.github.pixdevsapps.Sealwax.svg.tpl`](papercraft/io.github.pixdevsapps.Sealwax.svg.tpl): flat pieces with a hard shadow, the seal in the theme's main colour, a pale @ |
| Arcade | [`arcade/io.github.pixdevsapps.Sealwax.svg.tpl`](arcade/io.github.pixdevsapps.Sealwax.svg.tpl): the same seal in 16 by 16 pixels |

![Sealwax's Papercraft (top) and Arcade (bottom) icons under Tokyo Night, Catppuccin Latte, Gruvbox, Rosé Pine, Matte Black and Retro 82](preview.png)

Under *Original*, or outside Omarchy, Sealwax keeps its own red seal.

## Install

Omarchy lays a set in `~/.config/omarchy/icons/<set>/` over its built-in set of the same name,
icon by icon. This line puts both templates there and redraws the set in use:

```sh
for s in papercraft arcade; do d=~/.config/omarchy/icons/$s && mkdir -p "$d" && curl -fsSL -o "$d/io.github.pixdevsapps.Sealwax.svg.tpl" "https://raw.githubusercontent.com/PixDevsApps/sealwax/main/contrib/omarchy-icons/$s/io.github.pixdevsapps.Sealwax.svg.tpl"; done && omarchy icons set "$(omarchy-icons-current --id)"
```

From a checkout, copying the two folders' files to the same places does the same. After that
the icon follows every theme switch and every `omarchy icons set`. To take them off, delete the
two files and run the `omarchy icons set` part again: Sealwax's own icon comes back.

## How it works

`omarchy-theme-set-icons` fills each template's `{{ icon_* }}` colours from the theme, writes the
icon to `~/.local/state/omarchy/current/icons/` and links it once as
`~/.local/share/icons/hicolor/scalable/apps/io.github.pixdevsapps.Sealwax.svg`. If a file of
your own is already at that path, Omarchy leaves it there and draws nothing over it. That user
icon folder comes before the system's and the Flatpak's icon folders in the launcher's lookup,
so the drawn icon also shows for the Flatpak (read from Omarchy's shell; not yet tried with the
Flatpak installed). Which seal Sealwax's own About dialog shows hasn't been checked: GTK looks in
the same user folder first, but the Flatpak's sandbox may not see it.

The templates are drawn by [`tools/make-omarchy-icons.py`](../../tools/make-omarchy-icons.py);
change them there and run it again.
