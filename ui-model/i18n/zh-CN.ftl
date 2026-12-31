# Sealwax 简体中文目录。英文源文案见 en.ftl。
# 译文沿用原有消息 ID、变量名、配置项、搜索语法和快捷键。

## 主菜单、命令面板和键盘快捷键

category-navigation = 导航
category-messages = 邮件
category-compose = 写邮件
category-view = 视图
category-general = 常规
category-rules = 规则

main-menu = 主菜单
menu-help = 帮助

action-next-message = 下一封邮件
action-previous-message = 上一封邮件
action-next-in-conversation = 会话中的下一封邮件
action-previous-in-conversation = 会话中的上一封邮件
action-scroll-message-down = 向下滚动邮件
action-scroll-message-up = 向上滚动邮件
action-open-message = 打开邮件
action-back-to-list = 返回列表
action-search = 搜索
action-save-search = 保存搜索
action-rename-search = 重命名搜索…
action-remove-search = 移除搜索
action-go-to-inbox = 前往收件箱
action-go-to-starred = 前往星标邮件
action-go-to-sent = 前往已发送
action-go-to-drafts = 前往草稿
action-go-to-all-inboxes = 前往所有收件箱
action-go-to-folder = 前往文件夹…
# { $number } 是账户在侧栏中的序号，取值为 1 至 9。
action-go-to-account = 前往第 { $number } 个账户
action-archive = 归档
action-delete = 删除
action-junk = 移至垃圾邮件
action-move-to = 移至…
action-star = 添加或取消星标
action-mark-read = 标记为已读
action-mark-unread = 标记为未读
action-mark-folder-read = 将文件夹标记为已读
action-empty-trash = 清空已删除邮件
action-new-folder = 新建文件夹…
action-rename-folder = 重命名文件夹…
action-delete-folder = 删除文件夹…
action-select = 选择
action-undo = 撤销
action-print = 打印…
action-show-original = 查看原始邮件
action-save-message = 另存为 .eml…
# 未命名的 [[open_with]] 项在 config.toml 中的序号。
action-open-with-number = 打开方式 { $number }
action-unsubscribe = 取消订阅…
action-pin-sender = 置顶发件人
action-pin-domain = 置顶域名
action-unpin-sender = 取消置顶发件人
action-compose = 写邮件
action-reply = 回复
action-reply-all = 回复所有人
action-reply-sender = 回复发件人
action-forward = 转发
action-forward-as-attachment = 作为附件转发
action-send = 发送
action-edit-draft = 编辑草稿
action-quick-reply = 快速回复
action-reply-in-composer = 在写信窗口打开回复
action-attach-file = 添加附件…
action-sign-message = 对邮件签名
action-encrypt-message = 加密邮件
action-attach-public-key = 附上我的公钥
action-show-cc-bcc = 添加抄送和密送
action-discard-draft = 丢弃草稿
action-close-composer = 关闭写信窗口
action-bold = 粗体
action-italic = 斜体
action-underline = 下划线
action-strikethrough = 删除线
action-bulleted-list = 项目符号列表
action-numbered-list = 编号列表
action-insert-link = 插入链接…
action-quote = 引用
action-indent = 增加缩进
action-outdent = 减少缩进
action-clear-formatting = 清除格式
action-composer-undo = 撤销输入
action-composer-redo = 重做输入
action-paste-as-text = 粘贴为纯文本
action-expand-all = 展开所有邮件
action-collapse-all = 折叠所有邮件
action-show-images = 显示图片
action-always-show-images = 始终显示此发件人的图片
action-refresh = 刷新
action-toggle-sidebar = 显示或隐藏侧栏
action-toggle-reading-pane = 显示或隐藏阅读窗格
action-command-palette = 命令面板
action-group-by-sender = 按发件人分组
action-group-by-domain = 按域名分组
action-group-by-conversation = 按会话分组
action-dont-group = 不分组
action-add-account = 添加账户
action-move-account-up = 上移账户
action-move-account-down = 下移账户
action-edit-account = 编辑账户
action-edit-signature = 签名…
action-remove-account = 移除账户
action-shortcuts = 键盘快捷键
action-preferences = 偏好设置（config.toml）
action-customize-shortcuts = 自定义快捷键（keys.toml）
action-language = 语言…
action-rebuild-search-index = 重建搜索索引
action-start-at-login = 登录时启动 Sealwax
action-default-mail-app = 将 Sealwax 设为默认邮件应用…
action-user-guide = 用户指南
action-contact-support = 联系支持…
action-report-issue = 报告问题
action-about = 关于 Sealwax
action-check-for-updates = 检查更新…
action-quit = 退出
action-pinned-senders = 置顶发件人列表…
action-edit-rules = 规则…
action-new-rule-from-message = 根据此邮件创建规则…
action-junk-sender = 始终将此发件人的邮件移至垃圾邮件
action-trust-sender = 永不将此发件人的邮件移至垃圾邮件
action-apply-rules = 将规则应用于此文件夹

## 所选邮件的操作

triage-not-junk = 不是垃圾邮件
triage-star = 添加星标
triage-unstar = 取消星标

## 通用对话框按钮

dialog-cancel = 取消
dialog-save = 保存

## 语言对话框

language-heading = 语言
language-body = 下次启动 Sealwax 时，菜单和提示会使用你选择的语言。收发的邮件不受影响。
language-choice = 语言
language-system = 跟随系统（{ $language }）
language-saved = 语言设置已保存
language-saved-restart = 下次启动 Sealwax 时将使用{ $language }
language-file-mistakes = config.toml 有误。请修正后重新选择语言
language-not-saved = 无法将语言设置保存到 config.toml

## 键盘快捷键对话框

shortcuts-in = { $place ->
    [panes] 在侧栏、邮件列表和阅读窗格中
    [list] 在邮件列表中
    [reader] 在阅读窗格中
    [composer] 在写信窗口中
   *[mail] 在邮件列表和阅读窗格中
}
shortcuts-keys-in = { $place ->
    [panes] 在侧栏、邮件列表和阅读窗格中按 { $keys }
    [list] 在邮件列表中按 { $keys }
    [reader] 在阅读窗格中按 { $keys }
    [composer] 在写信窗口中按 { $keys }
   *[mail] 在邮件列表和阅读窗格中按 { $keys }
}
shortcuts-not-available = 暂不可用

## 命令面板

palette-placeholder = 输入命令
palette-entry = 命令面板
palette-list = 命令
palette-empty = 没有匹配的命令

## 日期和时间

# 周一为 1，周日为 7。
date-weekday-short = { $weekday ->
    [1] 周一
    [2] 周二
    [3] 周三
    [4] 周四
    [5] 周五
    [6] 周六
   *[7] 周日
}
date-weekday = { $weekday ->
    [1] 星期一
    [2] 星期二
    [3] 星期三
    [4] 星期四
    [5] 星期五
    [6] 星期六
   *[7] 星期日
}
date-month-short = { $month }月
date-month = { $month }月
# { $month } 已包含“月”。
date-day-month = { $month }{ $day }日
date-day-month-year = { $year }年{ $month }{ $day }日
date-long = { $year }年{ $month }{ $day }日
date-numeric = { $year }-{ $month }-{ $day }
date-line-today = { $time }（{ $ago }）
date-ago-now = 刚刚
date-ago-minutes = { $minutes } 分钟前
date-ago-hours = { $hours } 小时前
date-line-yesterday = 昨天 { $time }
date-yesterday = 昨天
date-line-week = { $weekday } { $time }
date-line-year = { $date } { $time }
date-line-future = { $date } { $time }
date-full = { $date } { $weekday } { $time }（{ $offset }）

## 邮件标题栏中的收件人和附件

reader-to-undisclosed = 收件人未公开
reader-to-me = 我
reader-to = { $rest ->
    [0] 发给 { $names }
   *[other] 发给 { $names }，另有 { $rest } 位收件人
}
reader-type-file = 文件
reader-attachment-count = { $count } 个附件

## 证书警告的详情对话框

status-details-close = 关闭
status-details-retry = 重试
status-details-heading = Sealwax 为何停止连接 { $name }
status-server-line = { $what }：{ $host }，端口 { $port }，{ $security }
status-server-imap = 收件服务器（IMAP）
status-server-pop3 = 收件服务器（POP3）
status-server-smtp = 发件服务器（SMTP）
status-details-pinned =
    Sealwax 会在登录前验证服务器证书。{ $host } 提供的证书已与之前信任的证书不同。{ $host } 在本机运行，提供服务的程序（例如 Proton Mail Bridge）可能在重新安装等情况下生成了新证书。Sealwax 不会登录无法验证的服务器。

    若要信任新证书，请在 accounts.toml 中为该服务器填写新证书的 SHA-256 指纹（参见用户指南），然后选择“重试”。

    { $imap }
    { $smtp }
status-details-unverified =
    Sealwax 会在登录前验证服务器证书，但目前无法验证 { $host } 的证书。证书可能已经更换或过期，你所在的办公、学校或酒店网络也可能正在检查加密连接。Sealwax 不会登录无法验证的服务器。

    请换一个网络，然后选择“重试”。如果问题持续，请向邮件服务商咨询证书问题。

    { $imap }
    { $smtp }

## 新邮件的桌面通知

notify-archive = 归档
notify-mark-read = 标记为已读
notify-count-title = 新邮件
notify-gone = 邮件已移动或删除
notify-unknown-sender = 未知发件人
notify-no-subject = （无主题）
notify-new-messages = { $count } 封新邮件
notify-senders-two = { $first }和{ $second }
notify-senders-three = { $first }、{ $second }和{ $third }
# { $others } 取自 notify-others。
notify-senders-more = { $first }、{ $second }、{ $third }和{ $others }
notify-others = 另外 { $count } 位发件人

## 移动邮件与前往文件夹

move-title = 将 { $count } 封邮件移至…
move-go-title = 前往文件夹…
move-all-inboxes = 所有收件箱
move-list = 文件夹
move-empty = 没有匹配的文件夹
move-spoken-move = 移至 { $title }
move-spoken-move-detail = 移至 { $title }，{ $detail }
move-spoken-go = 前往 { $title }
move-spoken-go-detail = 前往 { $title }，{ $detail }
move-detail-account = { $detail } · { $account }

## 保存的搜索

saved-search-save-heading = 保存搜索
saved-search-limit = Sealwax 最多可保存 { $count } 项搜索，请先移除一项
saved-search-folder-gone = 此搜索对应的文件夹已不存在，请移除此搜索或重新保存
saved-search-rename-heading = 重命名“{ $name }”
saved-search-rename = 重命名
saved-search-name = 名称

## 新建、重命名和删除文件夹

folder-why-gone = 文件夹已不存在
folder-why-no-subfolders = 此文件夹无法包含子文件夹
folder-why-special = 特殊文件夹的名称和位置不可更改
folder-why-holds-special = 此文件夹包含特殊文件夹
folder-why-not-folder = 这不是文件夹
folder-why-no-account = 账户已不存在
folder-why-closing = Sealwax 正在退出
folder-offline = { $name } 当前离线。重新连接后即可修改文件夹。
folder-new-heading = 在 { $account } 中新建文件夹
folder-new-sub-heading = 在“{ $name }”中新建子文件夹
folder-rename-heading = 重命名“{ $name }”
folder-create = 创建
folder-rename = 重命名
folder-delete = 删除
folder-name = 文件夹名称
folder-created = 已创建“{ $name }”
folder-create-failed = 无法创建“{ $name }”：{ $why }
folder-renamed = 已将“{ $old }”重命名为“{ $name }”
folder-rename-failed = 无法重命名“{ $old }”：{ $why }
folder-deleted = 已删除“{ $name }”
folder-delete-failed = 无法删除“{ $name }”：{ $why }
folder-no-engine = 尚未连接邮件引擎
folder-delete-heading = 要删除“{ $name }”及其所有内容吗？
folder-delete-empty = { $place ->
    [local] Sealwax 将从本机永久删除“{ $name }”。该文件夹没有邮件。
   *[server] 服务器将永久删除“{ $name }”。该文件夹没有邮件。
}
folder-delete-subfolders = { $place ->
    [local] Sealwax 将从本机永久删除“{ $name }”及其{ $under }。这些文件夹没有邮件。
   *[server] 服务器将永久删除“{ $name }”及其{ $under }。这些文件夹没有邮件。
}
folder-delete-messages = { $place ->
    [local] Sealwax 将从本机永久删除“{ $name }”及其中的 { $held }。
   *[server] 服务器将永久删除“{ $name }”及其中的 { $held }。
}
folder-delete-all = { $place ->
    [local] Sealwax 将从本机永久删除“{ $name }”、其{ $under }及这些文件夹中的 { $held }。
   *[server] 服务器将永久删除“{ $name }”、其{ $under }及这些文件夹中的 { $held }。
}
# 用在上面的删除确认提示中。
folder-its-subfolders = { $count } 个子文件夹
folder-the-messages = { $count } 封邮件
folder-name-empty = 请输入文件夹名称。
folder-name-delimiter = 文件夹名称不能包含“{ $delimiter }”，因为该字符用于分隔此账户的文件夹层级。
folder-name-wildcard = 文件夹名称不能包含“*”或“%”。
folder-name-control = 文件夹名称不能包含换行符。
folder-name-taken = 此处已有同名文件夹。
folder-name-hidden = 其他邮件应用将此名称用于存放内部数据，Sealwax 会隐藏同名文件夹。
folder-why-name-empty = 请输入文件夹名称
folder-why-name-delimiter = “{ $delimiter }”用于分隔此账户的文件夹层级，不能出现在文件夹名称中
folder-why-name-wildcard = 文件夹名称不能包含“*”或“%”
folder-why-name-control = 文件夹名称不能包含换行符
folder-why-name-taken = 此处已有同名文件夹
folder-why-name-hidden = 其他邮件应用将此名称用于存放内部数据，Sealwax 会隐藏同名文件夹
folder-why-offline = 账户离线
folder-why-not-allowed = 此文件夹不支持该操作
folder-why-missing = 文件夹已不存在
folder-why-refused = 服务器返回“{ $text }”
folder-why-lost = 连接已断开，Sealwax 会在重新连接后读取文件夹
folder-why-store = 本地邮件存储出错

## 置顶发件人

pins-why-select = 请选择一封邮件
pins-why-unloaded = 所选邮件尚未加载
pins-why-sender-pinned = 已置顶此发件人
pins-why-group-sender = 按发件人分组后即可置顶单个发件人
pins-why-domain-pinned = 已置顶此域名
pins-why-group-domain = 按域名分组后即可置顶单个域名
pins-why-group-not-pinned = 此分组尚未置顶
pins-why-sender-is-pinned = 已置顶该发件人
pins-why-no-domain = 该发件人没有域名
pins-why-domain-is-pinned = 已置顶该域名
pins-why-sender-not-pinned = 该发件人尚未置顶
pins-why-not-command = 此操作与置顶无关
pins-n-senders = { $count } 位发件人
pins-pinned = 已置顶 { $who }
pins-pinned-until-read = 已置顶 { $who } 的未读邮件
pins-keep-pinned = 保持置顶
pins-unpinned = 已取消置顶 { $key }
pins-removed = 已取消 { $count } 项置顶
pins-undo = 撤销
pins-heading = 置顶发件人列表
pins-description = 这些发件人的邮件会显示在各收件箱和“所有收件箱”的顶部。可从邮件的右键菜单置顶发件人或域名。
pins-none = 没有置顶项
pins-none-hint = 在邮件菜单中选择“置顶发件人”或“置顶域名”
pins-kind-sender = 发件人
pins-kind-domain = 域名
pins-until-read = 直到读完
pins-always = 始终置顶
pins-mode-tooltip = 设置邮件的置顶时长：读完即取消置顶，或在收件箱中始终置顶
pins-mode-label = 置顶时长
pins-unpin = 取消置顶

## 邮件列表的右键菜单

message-menu-label = 邮件菜单

## 邮件操作、系统文件夹名称和提示

folder-role-inbox = 收件箱
folder-role-drafts = 草稿
folder-role-sent = 已发送
folder-role-archive = 归档
folder-role-junk = 垃圾邮件
folder-role-trash = 已删除邮件
triage-why-already-read = 已是已读状态
triage-why-already-unread = 已是未读状态
triage-why-no-other-folder = 此账户没有其他文件夹
triage-why-not-mail-action = 此操作不适用于邮件
triage-why-already-archived = 已归档
triage-why-no-archive = 此账户没有归档文件夹
triage-why-no-inbox = 此账户没有收件箱
triage-why-no-junk = 此账户没有垃圾邮件文件夹
triage-why-already-there = 邮件已在该文件夹
triage-why-no-folder-for-it = 此账户没有对应的文件夹
triage-why-folders-gone = 邮件所在的文件夹已不存在
triage-why-several-accounts = 这些邮件分属多个账户
triage-messages = { $count } 封邮件
triage-conversation-messages = 会话中的 { $count } 封邮件
# { $n } 取自上面两条消息，已包含量词和“邮件”。
triage-done-read = 已将 { $n }标记为已读
triage-done-unread = 已将 { $n }标记为未读
triage-done-star = 已为 { $n }添加星标
triage-done-unstar = 已取消 { $n }的星标
triage-done-archive = 已归档 { $n }
triage-done-delete-for-good = 已永久删除 { $n }
triage-done-delete-moved = 已将 { $n }移至{ $folder }
triage-done-delete = 已删除 { $n }
triage-done-not-junk = 已将 { $n }标记为非垃圾邮件并移回收件箱
triage-done-junk = 已将 { $n }移至垃圾邮件
triage-done-move = 已将 { $n }移至“{ $folder }”
triage-another-folder = 其他文件夹
triage-done-and-left = { $text }。{ $left }
# { $n } 已包含数量，{ $count } 的所有值共用一种译法。
triage-left-already-archived = { $count ->
   *[other] { $n }原本已归档
}
triage-left-already-junk = { $count ->
   *[other] { $n }原本就在垃圾邮件文件夹中
}
triage-left-already-in = { $count ->
   *[other] { $n }原本就在“{ $folder }”中
}
triage-left-no-archive = { $count ->
   *[other] 没有归档文件夹，{ $n }仍留在原处
}
triage-left-no-junk = { $count ->
   *[other] 没有垃圾邮件文件夹，{ $n }仍留在原处
}
triage-left-no-messages-folder = { $count ->
   *[other] “{ $folder }”无法存放邮件，{ $n }仍留在原处
}
triage-left-gone = { $count ->
   *[other] { $n }已不存在
}
triage-left-as-was = { $count ->
   *[other] { $n }未作更改
}
triage-folder-nothing-unread = “{ $name }”中没有未读邮件
triage-folder-read = 已将“{ $name }”中的 { $n }标记为已读
triage-trash-empty = { $account } 的已删除邮件文件夹已空
triage-trash-emptied = 已清空 { $account } 的已删除邮件，永久删除了 { $n }
triage-undone = 已撤销
triage-undone-and-lost = 已撤销。{ $text }
triage-lost-deleted = { $count ->
   *[other] { $n }已永久删除，无法恢复
}
triage-lost-unknown = 找不到要恢复的 { $n }
triage-lost-read-below = 服务器上较早的 { $n }仍为已读
triage-lost-expunge-below = 服务器上较早的 { $n }仍处于永久删除状态
triage-notice-lead = { $text }。{ $lead }
triage-store-failed = 无法将更改保存到邮件存储
triage-nothing-to-change = 无需更改
triage-undo-failed = 无法撤销此更改
# { $named } 决定是否显示账户名称。
triage-refused-flags = { $count ->
   *[other] { $named ->
        [yes] { $account }：服务器未更改 { $n }，邮件已恢复原状
       *[no] 服务器未更改 { $n }，邮件已恢复原状
    }
}
triage-refused-move = { $count ->
   *[other] { $named ->
        [yes] { $account }：服务器未移动 { $n }，邮件已回到原处
       *[no] 服务器未移动 { $n }，邮件已回到原处
    }
}
triage-refused-expunge = { $count ->
   *[other] { $named ->
        [yes] { $account }：服务器未删除 { $n }，邮件已恢复
       *[no] 服务器未删除 { $n }，邮件已恢复
    }
}
triage-refused-folder-read = { $count ->
   *[other] { $named ->
        [yes] { $account }：服务器未将 { $n }标记为已读，邮件已恢复原状
       *[no] 服务器未将 { $n }标记为已读，邮件已恢复原状
    }
}
triage-refused-copy = { $named ->
    [yes] { $account }：服务器未按规则复制 { $n }
   *[no] 服务器未按规则复制 { $n }
}
triage-refused-empty-trash = { $count ->
   *[other] { $named ->
        [yes] { $account }：服务器未删除较早的 { $n }，它们仍在已删除邮件文件夹中
       *[no] 服务器未删除较早的 { $n }，它们仍在已删除邮件文件夹中
    }
}

## 应用的通知和标题（application.rs）

# 点击横幅上的“重试”后显示的通知。
app-reconnecting = 正在重新连接…
app-trying-again = 正在重试…
# 显示搜索结果时邮件列表上方的标题。
app-search-heading = 搜索
# 无法获取操作所需的邮件时显示的通知。
app-selection-not-loaded = 部分选中的邮件未能及时加载，未做任何更改
app-conversation-not-loaded = 此会话中的邮件未能加载，未做任何更改
app-sender-not-loaded = 此发件人的邮件未能加载，未做任何更改
# 操作仍在获取邮件时，所选邮件已改变。
app-selection-changed = 选择已更改，未执行任何操作
# 汇总所有账户收件箱时的邮件列表标题。
app-all-inboxes = 所有收件箱
# 清空已删除邮件时，未知账户名称的替代文字。
app-the-account = 该账户
# 用于撤销操作的通知按钮。
app-undo = 撤销
# { $error } 是邮件存储返回的英文错误原因。
app-store-not-opened = 无法打开邮件存储：{ $error }

## 重建搜索索引和关闭窗口时的提示（search.rs、background.rs）

# 重建搜索索引时显示的通知。{ $messages } 是邮件数量，{ $seconds } 是耗时秒数，如“2.5”。
app-index-rebuilding = 正在重建搜索索引…
app-index-failed = 无法重建搜索索引
# { $count } 是邮件数量，{ $formatted } 是带千位分隔符的同一个数字，如“1,234”。
app-index-messages = { $count ->
    [1] { $count } 封邮件
   *[other] { $formatted } 封邮件
}
app-index-rebuilt = 搜索索引已重建，共 { $messages }，用时 { $seconds } 秒
# 桌面未读计数中未命名账户的名称。{ $number } 是它在侧栏中的序号，从 1 开始。
mailbox-account-number = 账户 { $number }
# 关闭最后一个窗口后 Sealwax 继续运行时显示的桌面通知。{ $key } 是退出快捷键，如 Ctrl+Q。
app-background-title = Sealwax 仍在运行
app-background-quit-key = 如需退出，请打开 Sealwax 并按 { $key }。
app-background-quit-menu = 如需退出，请打开 Sealwax 并在菜单中选择“退出”。
# { $quit } 是上面两句话中的一句。保留 enabled = false、[background] 和 config.toml。
app-background-body = 窗口关闭后，邮件仍会同步，新邮件也会继续通知。{ $quit } 如需在关闭窗口时退出，请在 config.toml 的 [background] 下设置 enabled = false。

## 主窗口的窗格、按钮和空状态（window/mod.rs、window/empty.rs、window/tooltips.rs）

# 文件夹列表的窗格标题，也是窄窗口中打开它的按钮文字。
window-folders = 文件夹
# 邮件列表旁的写邮件按钮。
window-new = 写邮件
window-new-message = 写新邮件
# 阅读窗格工具栏中的图标按钮，用作提示和无障碍名称。
window-back-to-list = 返回邮件列表
# 窄窗口的窗格标题和无障碍名称。
window-page-messages = 邮件列表
window-page-message = 邮件
window-page-mail = 邮件
# 图标按钮的提示。{ $label } 是按钮名称，{ $keys } 是快捷键，如“c, Ctrl+N”。
window-tooltip-keys = { $label }（{ $keys }）
# 邮件列表为空。
empty-folder-title = 没有邮件
empty-folder-description = 此文件夹中的邮件会显示在这里。
empty-add-account = 添加账户
empty-no-accounts-title = 尚未添加账户
empty-no-accounts-body = 添加第一个账户。使用邮箱地址和密码，或通过 Microsoft 登录。
# 按钮下方的提示。{ $keys } 是命令面板的快捷键，如“Ctrl+Shift+P / F1”。
empty-palette-hint = 也可按 { $keys } 查看所有命令
empty-palette-hint-unbound = 也可打开命令面板查看所有命令
# 尚未选中邮件时的阅读窗格。
empty-no-message-title = 未选中邮件
empty-no-message-body = 在列表中选择一封邮件，即可在这里阅读。
# 多选模式下的阅读窗格。
empty-batch-title = 未选中邮件
empty-batch-hint = 此处的操作会应用到所有选中的邮件。按 Esc 退出多选模式。
# { $count } 是选中的邮件数量。
empty-messages-selected = 已选中 { $count } 封邮件
# 分组页面中显示的邮件数量及未读数量。
empty-group-count = { $count } 封邮件
# { $count } 是邮件数量，{ $unread } 是未读数量。
empty-group-count-unread = { $count } 封邮件，{ $unread } 封未读
# { $counted } 是上面的两条计数消息之一。
empty-group-hint = { $counted }。此处的操作会应用到组内所有邮件。按 Enter 查看这些邮件。

## 窗口上方关于密钥环、账户和网络问题的横幅（window/banner.rs）

# 每种状态都有单行标题、说明和按钮。
# { $name } 是账户名称，{ $host } 是服务器主机名。
banner-no-keyring-title = 找不到密钥环
banner-no-keyring-body = 密码和登录凭据只会保存在内存中，退出 Sealwax 后，下次需要重新输入。启动 gnome-keyring 等兼容 Secret Service 的服务即可保存凭据。
banner-certificate-title = Sealwax 已停止连接 { $name }
banner-certificate-body = { $host } 的证书已无法通过验证。Sealwax 只会登录验证通过的服务器。检查加密连接的网络可能导致此问题，请换一个网络后点击“重试”。
banner-sign-in-title = { $name } 需要重新登录
banner-sign-in-browser-body = Microsoft 已结束此会话。Sealwax 会保留现有邮件，重新登录后恢复同步。
banner-sign-in-password-body = 服务器不再接受 Sealwax 保存的密码。Sealwax 会保留现有邮件，重新输入密码后恢复同步。
banner-add-again-title = 需要重新添加 { $name }
banner-add-again-body = 此账户保存了非 Microsoft 服务器。Sealwax 只向 Microsoft 服务器提供 Microsoft 登录凭据，因此已停止连接。请在主菜单中选择“移除账户”，然后重新添加。
banner-sending-off-title = { $name } 无法发送邮件
banner-sending-off-body = Microsoft 365 已为此邮箱或所属组织关闭 SMTP AUTH，邮件会留在发件箱。请联系组织管理员为你的邮箱启用 SMTP AUTH。Sealwax 会自动重试。
banner-quota-title = { $name } 的邮箱已满
banner-quota-body = 服务器已无剩余空间，新邮件可能被退回，更改也无法保存。请删除不需要的邮件，或联系服务提供商扩容。
banner-partial-title = { $name } 中的部分文件夹未更新
banner-partial-body = Sealwax 无法同步这些文件夹。其他文件夹仍可正常使用，Sealwax 会自动重试。
banner-uncertain-title = 有一封邮件可能已经发出
banner-sent-copy-title = 有一封已发送的邮件不在“已发送”文件夹中
banner-offline-title = 当前处于离线状态
banner-offline-body = Sealwax 会显示已有邮件，并在网络恢复后继续同步。
banner-offline-waiting-body = Sealwax 会显示已有邮件、保留你的更改，并在网络恢复后提交。
banner-unreachable-one-title = 无法连接邮件服务器
banner-unreachable-title = 无法连接邮件服务器
banner-unreachable-body = Sealwax 会显示已有邮件并自动重试。请检查连接，或换一个网络。
banner-unreachable-waiting-body = Sealwax 会显示已有邮件、保留你的更改并自动重试。请检查连接，或换一个网络。
# 离线提示栏的短标签。{ $count } 是等待提交到服务器的更改数量。
banner-waiting = { $count } 项待同步
# 横幅按钮。“重试”和“详情”属于证书问题提示。
banner-dismiss = 关闭
banner-details = 详情
banner-retry = 重试
banner-try-again = 重试
banner-sign-in = 登录
banner-type-password = 重新输入密码
banner-choose = 选择…
banner-open-file = 打开文件
# 还有其他待处理状态时追加在横幅说明后。{ $count } 是这些状态的数量，至少为 1。
banner-more-sign-in = 另有 { $count } 个账户也需要重新登录。
banner-more-alike = 另有 { $count } 个账户遇到同样的问题。
banner-more-problems = 还有 { $count } 个问题待处理。
# { $body } 是横幅说明，{ $more } 是上述三句话之一。
banner-body-more = { $body }{ $more }

## 侧栏（window/sidebar.rs）

# 显示在账户名称旁的简短状态。
sidebar-status-synced = 已同步
sidebar-status-syncing = 同步中…
sidebar-status-offline = 离线
sidebar-status-needs-sign-in = 需要登录
sidebar-status-bad-certificate = 证书异常
sidebar-status-add-again = 需要重新添加
sidebar-status-sending-off = 无法发送
sidebar-status-quota-full = 邮箱已满
sidebar-status-partial = 部分已同步
# 侧栏底部显示在账户数量后的整体状态。
sidebar-summary-sign-in = 需要登录
sidebar-summary-add-again = 需要重新添加
sidebar-summary-all-synced = 全部已同步
# { $accounts } 是账户数量，如“2 个账户”，{ $state } 是上述状态之一。
sidebar-summary = { $accounts } · { $state }
sidebar-no-accounts = 没有账户
# { $count } 是账户数量。
sidebar-accounts = { $count } 个账户
# 所有收件箱的列表副标题。{ $unread } 是未读数量，{ $accounts } 是账户数量，如“2 个账户”。
sidebar-unread-accounts = { $unread } 封未读 · { $accounts }
# 文件夹的列表副标题。{ $count } 是数量，如“3 封未读”，{ $account } 是账户名称。
sidebar-count-account = { $count } · { $account }
sidebar-all-inboxes = 所有收件箱
# 文件夹的计数文字，用于无障碍标签及列表副标题。{ $count } 是数量。
sidebar-count-drafts = { $count } 封草稿
sidebar-count-unread = { $count } 封未读
# 文件夹行的无障碍名称。{ $name } 是文件夹名，{ $count } 是计数文字，或折叠文件夹及其子文件夹的未读数量。
sidebar-folder-count = { $name }，{ $count }
sidebar-folder-unread-below = { $name }，含子文件夹共 { $count } 封未读邮件
# 窄侧栏的文件夹按钮。{ $folder } 和 { $account } 分别是文件夹和账户名称。
sidebar-rail-folder = { $folder } · { $account }
# 账户标题的无障碍名称。{ $status } 是账户状态。
sidebar-account-label = { $name }，{ $status }
sidebar-account-label-unread = { $name }，{ $status }，{ $unread } 封未读
# 解释为何无法将文件夹标为已读。
sidebar-why-nothing-unread = 此文件夹没有未读邮件
# 文件夹的右键菜单项。
sidebar-new-subfolder = 新建子文件夹…
# 侧栏底部按钮的提示和无障碍名称。
sidebar-open-config = 打开 config.toml
# 已保存搜索上方的标题。
sidebar-searches = 已保存的搜索
# 已保存搜索的无障碍名称。{ $name } 是用户为它取的名称。
sidebar-saved-search = 已保存的搜索：{ $name }
# 展开账户其他文件夹的行及其无障碍名称。
sidebar-more-folders = 更多文件夹
sidebar-more-folders-in = { $account } 中的更多文件夹

## 邮件列表的日期分区（list/sections.rs）

# 邮件列表中的分区标题。
list-section-pinned = 已置顶
list-section-today = 今天
list-section-yesterday = 昨天
list-section-this-week = 本周
list-section-this-month = 本月
list-section-older = 更早

## 邮件列表的行、分组和搜索建议（list/row.rs、list/groups.rs、list/suggestions.rs）

# 邮件行的无障碍描述。各段文字与发件人、主题及时间用逗号连接。
list-row-unread = 未读
list-row-no-subject = 无主题
# { $count } 是会话中的邮件数量，至少为 2。
list-row-thread = { $count } 封邮件
list-row-pinned-sender = 已置顶发件人
list-row-starred = 已加星标
list-row-attachments = 有附件
# 行复选框的无障碍名称。
list-row-selected = 已选中
# 邮件行或发件人行图钉图标的提示。
list-pinned-sender = 已置顶发件人
list-pinned = 已置顶
# 列表中无主题邮件的占位文字。
list-no-subject = （无主题）
# 分组列表的无障碍名称。
list-groups-senders = 发件人
list-groups-conversations = 会话
# { $counted } 是组内计数，如“12 封邮件，3 封未读”。
list-group-conversation-of = 会话，{ $counted }
# 发件人行的无障碍描述。{ $name } 是名称，{ $key } 是地址或域名，{ $counted } 是组内计数，{ $time } 是最新邮件的时间。
list-group-label = { $name }，{ $key }，{ $counted }，最新邮件时间为 { $time }
list-group-label-pinned = { $name }，{ $key }，{ $counted }，最新邮件时间为 { $time }，已置顶
# 组内计数。{ $count } 是邮件数量，{ $unread } 是未读数量。
list-group-count = { $count } 封邮件
list-group-count-unread = { $count } 封邮件，{ $unread } 封未读
# 搜索框建议列表的无障碍名称。
list-suggestions = 搜索建议
# 搜索框推荐的联系人。{ $address } 是邮箱地址，{ $count } 是相关邮件的数量。
list-suggestion-detail = { $address } · { $count } 封邮件

## 邮件列表的搜索、筛选、空状态和分组方式（list/mod.rs）

# 搜索框的占位文字。保留 from:、has:attachment 和 is:unread 这三个搜索词。
list-search-placeholder = 搜索，例如 from: has:attachment is:unread
# 搜索框的无障碍名称。
list-search-label = 搜索邮件
# 搜索进行中和无结果时的列表副标题。
list-searching-all = 正在搜索所有文件夹…
list-searching = 正在搜索…
list-no-results = 没有搜索结果
# { $count } 是结果数量。
list-results = { $count } 条结果
# { $count } 是已显示的结果数量，还可加载更多。
list-results-more = { $count }+ 条结果
# { $counted } 是上述三条信息之一。
list-results-everywhere = { $counted }（所有文件夹）
# 列表上方的筛选项。
list-chip-all = 全部
list-chip-unread = 未读
list-chip-starred = 星标
list-chip-attachments = 有附件
# 搜索框下方的搜索范围，选项为当前文件夹及所有文件夹。
list-scope-caption = 搜索范围
list-scope-all = 所有文件夹
# 加载较早的邮件时显示在列表下方。
list-loading-older = 正在加载更早的邮件…
# 邮件列表的空状态标题和说明。
list-empty-nothing-title = 未选择文件夹
list-empty-nothing = 选择文件夹后即可查看其中的邮件。
list-empty-search = 没有符合搜索条件的邮件。
list-empty-unread-title = 没有未读邮件
list-empty-unread = 此处的邮件均已标为已读。
list-empty-starred-title = 没有星标邮件
list-empty-starred = 加了星标的邮件会显示在这里。
list-empty-attachments-title = 没有附件
list-empty-attachments = 含附件的邮件会显示在这里。
list-empty-conversations = 此文件夹中邮件的会话会显示在这里。
list-empty-senders = 此文件夹中邮件的发件人会显示在这里。
# 分组菜单的名称、选项及按钮提示。
list-group-by = 分组方式
list-group-none = 不分组
list-group-conversation = 会话
list-group-sender = 发件人
list-group-domain = 域名
list-group-tooltip-none = 不分组，每封邮件占一行
list-group-tooltip-conversation = 按会话分组
list-group-tooltip-sender = 按发件人分组
list-group-tooltip-domain = 按域名分组
# 分组列表下的提示。{ $count } 是带千位分隔符的数量，如“5,000”。
list-capped-conversations = 仅列出最近的 { $count } 个会话。可通过搜索查找更早的邮件。
list-capped-domains = 仅列出最近的 { $count } 个域名。可通过搜索查找更早的邮件。
list-capped-senders = 仅列出最近的 { $count } 位发件人。可通过搜索查找更早的邮件。


## 阅读窗格的工具栏、会话和邮件卡片

# 阅读窗格工具栏中上一封邮件按钮的提示和无障碍名称。
reader-previous = 上一封邮件
# 下一封邮件按钮的提示和无障碍名称。
reader-next = 下一封邮件
# 工具栏中更多操作菜单按钮的提示和无障碍名称。
reader-more = 更多
# 当前邮件在列表中的位置，显示在上一封和下一封按钮旁。{ $number } 是序号，{ $total } 是邮件总数。
reader-position = { $number } / { $total }
# 带快捷键的按钮提示。{ $title } 是命令名称，{ $keys } 是快捷键，如“e, y”。
reader-tooltip-keys = { $title }（{ $keys }）
# 命令不可用时的按钮提示。{ $named } 是普通提示，{ $reason } 是不可用的原因。
reader-tooltip-reason = { $named } · { $reason }

# 无主题邮件的标题。
reader-no-subject = （无主题）
# 展开或收起邮件头部详情的按钮提示和无障碍名称。
reader-details = 详情
reader-details-label = 详情
# 邮件头部详情的简短字段名称。
reader-details-from = 发件人
reader-details-reply-to = 回复地址
reader-details-to = 收件人
reader-details-cc = 抄送
reader-details-date = 日期
reader-details-list = 邮件列表 ID
# 展开后的邮件头部的无障碍描述。{ $name } 是发件人，{ $date } 是日期。
reader-card-header-label = { $name }，{ $date }，已展开
# 邮件纯文本和带格式正文的无障碍名称。
reader-text-label = 邮件文本
reader-body-label = 邮件正文

# 会话中折叠的较早邮件。{ $count } 是邮件数量。
reader-fold = { $count } 封更早的邮件
# 上述折叠行的无障碍名称。
reader-fold-label = { $count } 封更早的邮件已折叠，可展开查看
# 会话中的邮件数量。
reader-conversation-size = { $count } 封邮件
# 会话的无障碍名称。{ $size } 是邮件计数文字，如“12 封邮件”。
reader-conversation-label = 会话，{ $size }
# 打开会话时读出的提示。{ $size } 是邮件计数文字，{ $expanded } 是已展开的邮件数量。
reader-conversation-announce = 会话，{ $size }，已展开 { $expanded } 封
# 会话中折叠邮件的无障碍名称。{ $sender } 是发件人，{ $time } 是时间。
reader-row-label = { $sender }，{ $time }，已折叠
reader-row-label-unread = { $sender }，{ $time }，未读，已折叠

# 在邮件正文位置显示的提示。
reader-notice-gone = 此邮件已不在这里。
reader-notice-empty = 此邮件没有正文。
reader-notice-not-downloaded = 此邮件的其余内容尚未下载。
# 下载邮件时显示的提示。
reader-downloading = 正在下载…
# 提示旁的重试按钮。
reader-retry = 重试
reader-try-again = 再试一次
# 邮件以纯文本显示时的提示。
reader-text-fallback = 暂时无法显示带格式的内容，已切换为纯文本。
reader-text-no-sandbox = 在此 Flatpak 中，WebKit 无法在独立沙箱中显示带格式的内容，Sealwax 已切换为纯文本。
# 无法下载邮件时，在正文位置显示的原因。
reader-download-offline = 无法下载此邮件，因为连接不上邮件服务器。
reader-download-sign-in = 无法下载此邮件，请重新登录账户。
reader-download-gone = 服务器上已没有此邮件。
reader-download-store = 无法将此邮件保存到本机。
reader-download-keyring = 无法下载此邮件，因为 Sealwax 无法从密钥环读取账户的密码或登录凭据。如果密钥环已锁定，请解锁后重试。
reader-download-other = 无法下载此邮件。

# 缺少邮件或附件数据的原因，用作其他消息的句子片段。
reader-reason-offline = 无法连接邮件服务器
reader-reason-sign-in = 账户需要重新登录
reader-reason-gone = 服务器上已没有此邮件
reader-reason-store = 无法从本机读取数据
reader-reason-keyring = 无法从密钥环读取账户的密码或登录凭据
reader-reason-download = 下载失败
reader-reason-not-downloaded = 邮件尚未下载
reader-reason-unreadable = 无法从邮件中读取数据
reader-reason-closed = 邮件已不在阅读窗格中打开

## 邮件中的引用文字

# 展开和隐藏引用文字的“…”按钮提示及无障碍名称。
reader-quote-show = 显示引用文字
reader-quote-hide = 隐藏引用文字

## 在阅读窗格中打开的邮件附件

# 附加邮件上方的提示栏。{ $name } 是附件文件名。
reader-attached-bar = 附加邮件 · { $name }
# 无障碍名称。
reader-attached-label = 附加邮件
reader-attached-back = 返回
reader-attached-back-tooltip = 返回包含此附件的邮件
# 短暂显示在窗口底部的通知。
reader-attached-too-deep = 此邮件的嵌套层级过多，无法在这里打开。

## 显示内容与实际目标不符的链接

# 链接上方的警告标题。第一条用于地址被伪装，第二条用于链接文字与目标不符。
reader-link-disguised-title = 链接地址已被伪装
reader-link-mismatch-title = 链接文字与实际目标不符
# 标题下方的说明。{ $shown } 是显示的地址。保留加粗标签。
reader-link-shows = 显示的地址为 <b>{ $shown }</b>
# { $text } 是链接文字。保留加粗标签。
reader-link-says = 链接文字为 <b>{ $text }</b>
# 上述两条说明的无障碍版本，无加粗标签。
reader-link-shows-plain = 显示的地址为 { $shown }
reader-link-says-plain = 链接文字为 { $text }
# 链接的实际目标。{ $opens } 是地址，{ $path } 是后面的路径。保留加粗标签。
reader-link-opens = 实际打开 <b>{ $opens }</b>{ $path }
# 链接的无障碍描述。{ $title } 和 { $said } 是上述不带标签的文字，{ $opens } 是地址，{ $path } 是后面的路径。
reader-link-announce = { $title }。{ $said }。实际打开 { $opens }{ $path }。
# 打开链接前的确认对话框。
reader-link-ask-heading = 打开此链接？
# { $text } 是链接文字，{ $target } 是目标地址。保留加粗标签。
reader-link-ask-mismatch = 链接文字为 <b>{ $text }</b>，实际会打开 <b>{ $target }</b>。
# { $shown } 是链接显示的地址，{ $target } 是目标地址。保留加粗标签。
reader-link-ask-disguised = 链接以 <b>{ $shown }</b> 开头，实际会打开 <b>{ $target }</b>。
# 对话框中打开链接的按钮。
reader-link-open = 打开

## 会话下方的快速回复区域

# 回复输入框的占位文字。
reader-quick-placeholder = 写回复…
# 快速回复区域的标题及无障碍名称。
reader-quick-label = 快速回复
# 回复用户自己发出的邮件时显示的标题。
reader-quick-reply = 回复
# 快速回复区域的标题。{ $name } 是回复对象。
reader-quick-reply-to = 回复 { $name }
# 回复多人时，{ $name } 是第一人，{ $rest } 是其他人数。
reader-quick-reply-to-others = 回复 { $name } 和其他 { $rest } 人
# 打开完整写邮件窗口的按钮，无快捷键和有快捷键的版本。{ $keys } 是快捷键，如 Ctrl+Shift+E。
reader-quick-expand = 在写邮件窗口中打开
reader-quick-expand-keys = 按 { $keys } 在写邮件窗口中打开
# 快速回复发送按钮的文字、无障碍名称及提示中的命令名称。
reader-quick-send = 发送
reader-quick-send-label = 发送
reader-quick-send-tooltip = 发送

# 邮件头部按钮的提示和无障碍名称。
reader-card-reply = 回复
reader-card-reply-all = 回复全部
reader-card-reply-sender = 回复发件人
reader-card-forward = 转发
reader-card-edit-draft = 编辑草稿
# 邮件头部用于退出邮件列表的链接文字和提示。
reader-unsubscribe = 取消订阅
reader-unsubscribe-tooltip = 退出此邮件列表

## 邮件中的远程图片

# 隐藏图片时，邮件上方提示栏的无障碍名称。
remote-banner-label = 远程图片
remote-banner-text = 图片已隐藏，防止发件人得知你打开了此邮件。
remote-show-images = 显示图片
remote-always = 始终显示此发件人的图片
remote-no-sender = 此邮件没有发件人地址
remote-always-tooltip = 自动加载此发件人所有邮件中的图片
# 自动加载此发件人图片时显示的提示，包括无障碍名称、正文和关闭按钮。
remote-sender-note-label = 远程图片
remote-sender-note-text = 始终显示此发件人的图片。
remote-hide = 隐藏
remote-hide-tooltip = 重新隐藏此发件人的图片，加载前先询问

## 附件

# 保存所有附件的按钮文字、提示和无障碍名称。
attachment-download-all = 全部下载
attachment-download-all-tooltip = 将所有附件保存到一个文件夹
attachment-download-all-label = 全部下载
# 估算文件大小。{ $size } 是大小，如“1.2 MB”。
attachment-size-estimate = 约 { $size }
# 附件卡片按钮。
attachment-open = 打开
attachment-save = 保存
attachment-cancel = 取消
attachment-retry = 重试
# 按钮的无障碍名称。{ $name } 是文件名。
attachment-open-named = 打开 { $name }
attachment-save-named = 保存 { $name }
attachment-cancel-named = 取消下载 { $name }
attachment-retry-named = 重新下载 { $name }
# 附件的无障碍描述。{ $name } 是文件名，{ $kind } 是文件类型，{ $size } 是大小。
attachment-label = { $name }，{ $kind }，{ $size }
# 无法打开的附件的无障碍描述。{ $warning } 是原因。
attachment-danger-label = { $name }，{ $kind }，{ $size }，无法打开：{ $warning }
attachment-downloading = 正在下载…
# Sealwax 拒绝打开附件时的警告。
attachment-danger-program = Sealwax 已阻止打开此文件，因为它可以在你的电脑上运行程序。请仅在信任发件人时保存。
attachment-danger-disguised = Sealwax 已阻止打开此文件，因为文件名掩盖了真实类型。请仅在信任发件人时保存。
# 保存单个附件及选择全部附件保存位置的对话框标题。
attachment-save-title = 保存附件
attachment-folder-title = 下载所有附件
# 短暂显示在窗口底部的通知。{ $name } 是文件名。
attachment-saved = 已保存 { $name }
# { $error } 是系统返回的错误原因。
attachment-save-failed = 无法保存：{ $error }
attachment-not-a-message = 无法将此附件作为邮件读取。可保存后用其他程序打开。
attachment-copy-failed = 无法打开，因为未能在本机复制此文件。
# 无法下载附件的原因。{ $reason } 是不带句末标点的句子，如“无法连接邮件服务器”。
attachment-download-failed = 无法下载附件。{ $reason }。
attachment-get-failed = 无法获取附件。{ $reason }。
# 全部下载操作结束时的提示。{ $place } 是文件夹名称。
attachment-saved-none = 没有保存任何附件
# { $saved } 是已保存的附件数量，所有附件均已保存。
attachment-saved-all = 已将 { $saved } 个附件保存到 { $place }
# 已保存 { $total } 个附件中的 { $saved } 个。
attachment-saved-some = { $total } 个附件中有 { $saved } 个已保存到 { $place }

## 加密邮件和签名邮件

# 邮件无法解密时的提示，均以同一句话开头。
protection-encrypted-smime = 此邮件已加密。Sealwax 暂不支持读取 S/MIME 加密邮件。
protection-encrypted-flatpak = 此邮件已加密。Flatpak 版 Sealwax 无法访问你的 GnuPG 密钥环来解密，Arch 软件包支持此功能。
protection-encrypted-no-gnupg = 此邮件已加密。请安装 GnuPG，Sealwax 会使用你的密钥环解密。
protection-encrypted-no-key = 此邮件已加密。你的 GnuPG 密钥环中没有可用于解密此邮件的私钥。
protection-encrypted-failed = 此邮件已加密。GnuPG 未能解密，可能是取消了口令输入，或邮件已损坏。
# 邮件正文包含在签名中时显示的提示。
protection-signed-opaque = Sealwax 暂不支持这种签名格式，无法显示邮件正文。
# 正文上方简短的签名状态及其提示。{ $signer } 是签名密钥上的姓名和邮箱地址。
protection-signed-not-checked = 已签名 · 未检查
protection-signed-smime-tooltip = Sealwax 暂不支持检查 S/MIME 签名
protection-signed-flatpak-tooltip = Flatpak 版 Sealwax 无法访问你的 GnuPG 密钥环
protection-signed-no-gnupg-tooltip = 请安装 GnuPG 以检查 PGP 签名
protection-signed-partial-tooltip = 只有部分内容已签名，因此未检查签名
protection-signed-checked = { $signer } 签名 · 已验证
protection-signed-checked-tooltip = 签名有效。你的 GnuPG 密钥环信任此密钥，也确认了密钥上的发件人地址
protection-signed-unverified = { $signer } 签名 · 密钥未经验证
protection-signed-unverified-tooltip = 签名有效，但你的 GnuPG 密钥环未确认此密钥或密钥上的发件人地址。请向发件人核对密钥指纹，再在 GnuPG 中认证此密钥。
protection-signed-other = { $signer } 签名 · 签名者与发件人不同
protection-signed-other-tooltip = 签名有效，但密钥上的地址与发件人地址不同
protection-signed-distrusted = { $signer } 签名 · 密钥不受信任
protection-signed-distrusted-tooltip = 你的 GnuPG 密钥环将此密钥标记为不受信任
protection-signed-bad = 签名不匹配，邮件内容可能已被修改
protection-signed-bad-tooltip = GnuPG 检测到邮件内容与签名所覆盖的内容不符
protection-signed-expired = { $signer } 签名 · 已过期
protection-signed-expired-tooltip = 密钥或签名已过期
protection-signed-revoked = { $signer } 签名 · 密钥已吊销
protection-signed-revoked-tooltip = 密钥所有者已吊销此密钥，请勿信赖此签名
protection-signed-missing-key = 已签名 · 密钥环中没有此密钥
# { $key } 是密钥 ID。
protection-signed-missing-key-tooltip = 将密钥 { $key } 导入 GnuPG 以检查签名
protection-signed-error = 已签名 · 无法检查
protection-signed-error-tooltip = GnuPG 无法检查此签名
# 显示解密后的邮件时的简短状态及提示。
protection-decrypted = 已加密 · 已用你的密钥解密
protection-decrypted-tooltip = 解密后的文字只保留在内存中，不会保存到本机、纳入搜索或在回复时引用
# 已签名或加密的文字上下内容被省略时显示的说明及提示。
protection-left-out-unsigned = 已隐藏签名范围之外的内容
protection-left-out-unencrypted = 已隐藏加密范围之外的文字
protection-left-out-tooltip = 任何人都可以在已签名或加密的文字前后添加内容。选择“查看原始邮件”可查看完整邮件
# 上述说明的无障碍描述。{ $text } 是说明，{ $tooltip } 是提示。
protection-note-label = { $text }。{ $tooltip }。

## 打印、查看原始邮件和另存为 .eml

# 打印在邮件正文上方的信息，包括无主题占位文字和简短的字段名称。
export-no-subject = （无主题）
export-header-from = 发件人
export-header-to = 收件人
export-header-cc = 抄送
export-header-date = 日期
# 短暂显示在窗口底部的通知。{ $error } 是下列原因之一。
export-print-failed = 无法打印邮件：{ $error }。
# 打印失败提示中的原因片段。
export-print-store-closed = 邮件存储尚未打开
export-print-gone = 此邮件已不在这里
export-print-no-filter = 带格式的视图不可用
export-print-no-view = 所有邮件视图均在使用中
export-print-no-sandbox = 在此 Flatpak 中，WebKit 无法在独立沙箱中处理它
export-print-layout = 无法排版
export-print-header = 无法添加邮件头部
export-print-refused = 打印机拒绝了此任务
# 邮件内容尚未完全下载时，打印在正文所在位置。
export-print-not-downloaded = 此邮件的其余内容尚未下载。
# 查看原始邮件的对话框标题、文本的无障碍名称和等待提示。
export-original-title = 原始邮件
export-original-text-label = 原始邮件
export-original-reading = 正在读取邮件…
export-original-downloading = 正在从服务器下载原始邮件…
# { $reason } 是原因片段，如“无法连接邮件服务器”。
export-original-failed = 无法查看原始邮件：{ $reason }。
export-original-retry = 重试
# 将邮件保存为文件的对话框按钮及提示。另一个按钮显示在原文截断提示旁。
export-original-save = 另存为 .eml…
export-original-save-tooltip = 按服务器上的原始格式保存邮件
export-original-save-rest = 另存为 .eml…
# { $shown } 是已显示的内容大小，{ $total } 是总大小，如“1.2 MB”。
export-original-cut = 这封邮件共 { $total }，当前显示开头的 { $shown }。另存为 .eml 后可阅读完整内容。
# 选择邮件保存位置的对话框标题。
export-save-title = 保存邮件
# 短暂显示在窗口底部的通知。
export-save-downloading = 正在从服务器下载邮件…
# { $name } 是文件名。
export-save-done = 已保存 { $name }
# { $reason } 是原因片段，如“无法连接邮件服务器”。
export-save-failed-reason = 无法保存邮件：{ $reason }。
# { $error } 是系统返回的错误原因。
export-save-failed = 无法保存邮件：{ $error }

## 使用其他程序打开邮件

# “打开方式”命令在更多菜单、命令面板和通知中的标题。{ $name } 是 config.toml 中配置的名称。
open-with-title = 用 { $name } 打开
open-with-downloading = 正在从服务器下载邮件…
# { $title } 是用户配置的“打开方式”条目名称，{ $reason } 是下列原因之一。
open-with-not-started = 未能启动“{ $title }”：{ $reason }。
# { $error } 是系统返回的错误原因。
open-with-write-failed = 无法将邮件写入文件（{ $error }）
# { $program } 是程序名称或路径。
open-with-not-found = Sealwax 找不到程序“{ $program }”。如果它不在 PATH 中，请填写完整路径
open-with-denied = 无法运行“{ $program }”，请确认它是可执行程序
open-with-start-failed = 无法启动“{ $program }”（{ $error }）

## 退订

# 右键菜单中“退订”不可用时的提示。
unsubscribe-why-select = 请先选择一封邮件
unsubscribe-why-conversation-no-link = 此会话没有退订链接
unsubscribe-why-conversation-not-loaded = 此会话的邮件尚未加载
unsubscribe-why-sender-no-link = 此发件人的邮件没有退订链接
unsubscribe-why-sender-not-loaded = 此发件人的邮件尚未加载
unsubscribe-why-selected-no-link = 所选邮件没有退订链接
unsubscribe-why-selected-not-loaded = 部分所选邮件尚未加载

# 对话框标题。{ $name } 是发件人姓名，{ $count } 是发件人数。
unsubscribe-heading-one = 退订来自 { $name } 的邮件？
unsubscribe-heading-many = 退订来自 { $count } 位发件人的邮件？
# 两种对话框正文，取决于是否可一并处理发件人的已有邮件。
unsubscribe-body-offer = 选择“退订”后，Sealwax 才会联系发件人。
unsubscribe-body = 选择“退订”后，Sealwax 才会联系各位发件人。已有邮件会保留在原处。
unsubscribe-confirm = 退订
# { $host } 是发件人的网站或“发件人”，{ $address } 是邮件列表的地址，{ $sender } 是用户自己的地址。
unsubscribe-how-one-click = 一键退订：由 Sealwax 向 { $host } 提交请求
unsubscribe-how-mail = 使用 { $sender } 向 { $address } 发送退订邮件
unsubscribe-how-web = 在浏览器中打开 { $host } 的退订页面
unsubscribe-how-none = Sealwax 找不到可用的退订方式
unsubscribe-host-fallback = 发件人
unsubscribe-mail-subject = 主题：{ $subject }
unsubscribe-mail-text = 正文：{ $text }
# { $day } 是日期，{ $how } 是上面的一种退订方式。
unsubscribe-row-done = 已于 { $day } 退订。{ $how }
unsubscribe-open-page = 打开页面
# { $count } 是已在此处收到的邮件数，标题下方是三种处理方式。
unsubscribe-then-title = 这里已有来自该发件人的 { $count } 封邮件
unsubscribe-then-keep = 保留
unsubscribe-then-archive = 归档
unsubscribe-then-delete = 删除
# { $count } 是发件人数，{ $done } 是成功退订数，{ $failed } 是失败数。
unsubscribe-toast-one = 已退订
unsubscribe-toast-many = 已退订 { $count } 位发件人的邮件
unsubscribe-toast-failed = 退订失败，请稍后重试。
unsubscribe-toast-some = 已成功退订 { $done } 位发件人的邮件，另有 { $failed } 位退订失败。请稍后重试。

## 写邮件卡片的标题栏、字段、工具栏和底栏（app/src/composer/card.rs）

# 从头写邮件时的标题，也用于屏幕阅读器。
composer-new-message = 新邮件
# 回复、回复全部、转发和编辑草稿时的标题。
composer-title-reply = 回复
composer-title-reply-all = 回复全部
composer-title-forward = 转发
composer-title-draft = 草稿
# 标题栏中的标签，后面是发件地址。
composer-from = 发件人
composer-senders = 发件地址列表
composer-send-from = 选择发件地址
# 标题栏右侧按钮的提示和屏幕阅读器名称。
composer-minimize = 最小化
composer-restore = 还原
composer-expand = 展开
composer-shrink = 缩小
composer-save-and-close = 保存并关闭
# 收件人字段左侧的简短标签。
composer-field-to = 收件人
composer-field-cc = 抄送
composer-field-bcc = 密送
# 各地址输入框的屏幕阅读器名称。
composer-field-to-recipients = 收件人地址
composer-field-cc-recipients = 抄送地址
composer-field-bcc-recipients = 密送地址
composer-subject = 主题
# 工具栏菜单中的段落样式。当前样式也会显示在菜单按钮上。
composer-style-paragraph = 正文
composer-style-heading-1 = 一级标题
composer-style-heading-2 = 二级标题
composer-style-heading-3 = 三级标题
composer-style-preformatted = 预格式化文本
composer-paragraph-style = 段落样式
# “撤销”和“发送”按钮后面会显示各自的快捷键。
composer-undo = 撤销
composer-send = 发送
composer-getting-message = 正在获取原邮件…
composer-unsafe-filter = 无法安全打开编辑器：内容过滤器编译失败。
composer-unsafe-sandbox = 无法安全打开编辑器：WebKit 在此 Flatpak 环境中无法为编辑器启用独立沙箱。
# { $time } 是时间，如 14:32。
composer-draft-saved = 草稿已于 { $time } 保存
composer-draft-not-saved = 草稿未保存
# 关闭邮件、窗口或退出 Sealwax 时草稿无法保存的对话框。此时尚未关闭任何内容。
composer-unsaved-heading = 草稿未保存
composer-unsaved-body = Sealwax 无法保存您写的内容。内容只在这里，因此保持打开。
composer-unsaved-stay = 继续编辑
composer-unsaved-retry = 重试
composer-unsaved-close = 仍然关闭
composer-unsaved-quit = 仍然退出
# 关闭窗口或退出时保存耗时较长的对话框；全部保存后会自动消失。
composer-saving-heading = 仍在保存
composer-saving-body = 草稿仍在保存，或文件仍在添加。
composer-saving-stay = 保持打开
# { $size } 是含附件的邮件大小，{ $limit } 是服务器上限，如 26.2 MB。
composer-too-large-warning = 邮件含附件共 { $size }，超过此账户服务器的发送上限 { $limit }
composer-lacking-heading = 部分文件无法包含
composer-lacking-body =
    { $names }

    要在不包含这些文件的情况下转发吗？如需包含，请在 Sealwax 联网后重新转发。
composer-lacking-cancel = 取消
composer-lacking-forward = 不含文件转发

## 写邮件时的提示和错误

# { $name } 是文件名。
composer-attach-failed = 无法添加附件 { $name }
composer-attachments-store-closed = 打开邮件存储后才能添加附件
composer-images-store-closed = 打开邮件存储后才能添加图片
composer-key-store-closed = 打开邮件存储后才能附上你的密钥
composer-image-failed = 无法添加图片
composer-editor-stopped = 编辑器已停止，草稿保留在上次保存时的状态
composer-not-sent-stopped = 未发送：编辑器已停止，最后输入的内容可能缺失。请关闭后从“草稿”中重新打开。
composer-not-sent-not-ready = 未发送：编辑器尚未就绪。请稍后重试。
# { $why } 是简短原因，如“无法存储签名中的图片”。
composer-signature-failed-plain = 无法使用 HTML 签名（{ $why }），已改用纯文本签名
composer-signature-failed-none = 无法使用 HTML 签名（{ $why }），这封邮件将不含签名
composer-fix-address = 请先更正或移除标红的地址
composer-add-recipient = 请先添加收件人
composer-wait-attachments = 请等附件添加完成
composer-from-unsendable = 邮件未发送：Sealwax 暂时无法使用此发件地址（@ 前只支持英文字母、数字及 . _ + - 等符号）
# { $size } 是邮件大小，{ $limit } 是服务器上限，如 26.2 MB。
composer-not-sent-too-large = 邮件未发送：大小为 { $size }，超过此账户的服务器上限（{ $limit }）
composer-discard-failed = 无法丢弃草稿

## 写邮件时的对话框

composer-attach-files = 添加附件
# { $address } 是邮件地址。
composer-pick-key-heading = 要为 { $address } 使用哪把密钥？
composer-pick-key-body = 你的 GnuPG 密钥环中有多把与此地址关联的密钥，均未验证。请先向收件人核对指纹，再选择密钥。
composer-pick-key-use = 使用此密钥
composer-discard-heading = 丢弃此草稿？
composer-discard-body = 邮件及其附件将被删除。
composer-discard-confirm = 丢弃
composer-link-insert = 插入链接
composer-link-edit = 编辑链接
composer-link-body = 请输入网址（http 或 https）或邮件地址（mailto:）。
composer-link-address = 链接地址
composer-link-remove = 移除链接
composer-link-apply = 应用

## 收件人标签和建议（app/src/composer/recipients.rs）

# { $name } 是收件人姓名或地址。
composer-chip-remove = 移除 { $name }
# { $address } 是用户输入的内容。
composer-chip-invalid = { $address } 不是有效的邮件地址
# 建议列表的第二行。{ $address } 是邮件地址，{ $count } 是相关邮件数。
composer-suggestion-detail = { $address } · { $count } 封邮件

## 附件（app/src/composer/attachments.rs）

# 读取附件时暂时代替大小。
composer-attachment-adding = 正在添加…
composer-attachment-remove = 移除附件
# { $name } 是文件名。用于移除附件按钮的屏幕阅读器名称。
composer-attachment-remove-named = 移除 { $name }

## 邮件正文（app/src/composer/editor.rs）

composer-body = 邮件正文

## 写邮件卡片中显示的邮件存储错误（app/src/composer/store_backend.rs）

composer-error-quitting = Sealwax 正在退出
composer-error-store-closed = 邮件存储尚未打开。
composer-error-no-account = 没有可用于发送邮件的账户。请先添加账户。
composer-error-message-unreadable = 无法读取这封邮件。
composer-error-message-gone = 这封邮件已不存在。
composer-error-folder-gone = 这封邮件所在的文件夹已不存在。
composer-error-draft-unsaved = 无法保存草稿。
composer-error-download-failed = 无法下载这封邮件。请在 Sealwax 联网后重试。
composer-error-files-unsaved = 无法将邮件中的文件保存到此电脑。请确认磁盘未满，然后重试。
composer-error-no-forward = 没有可转发的邮件。
composer-error-draft-unreadable = 无法读取草稿。
composer-error-draft-gone = 草稿已发送或丢弃。
composer-error-draft-sending = 正在发送这封邮件。可在主窗口中撤销发送。
composer-error-attach-message = 无法将这封邮件添加为附件。
composer-error-not-a-draft = Sealwax 无法将这封邮件作为草稿打开。
composer-error-send-unsaved = 草稿保存失败，邮件未发送。
composer-error-send-not-allowed = 无法发送此草稿：草稿正在发送或已不存在。
composer-error-queue-failed = 无法将邮件加入发送队列。
composer-error-no-server = 邮件未发送：此账户没有发件服务器。
composer-error-already-sending = 这封邮件已在发送中。
# HTML 签名不可用的原因，放在上面的错误提示括号内。
composer-signature-store-closed = 邮件存储尚未打开
composer-signature-images-failed = 无法存储签名中的图片
composer-signature-store-failed = 无法存储签名
composer-signature-file-failed = 无法读取签名文件
composer-signature-needs-store = HTML 签名需要邮件存储

# 无法保存快速回复草稿的原因，接在“回复未发送。”之后。
composer-save-store-closed = 邮件存储尚未打开。
composer-save-store-failed = 邮件存储出错。
composer-save-being-sent = 草稿正在发送。
composer-save-gone = 草稿已不存在。

## 发送快速回复（app/src/compose_actions.rs）

# { $why } 是一句说明原因的话。
compose-quick-not-sent = 回复未发送。{ $why }
compose-quick-choose-key = 有一位收件人对应多把密钥，请在编辑器中打开回复并选择密钥。
# { $problem } 说明密钥有何问题，末尾不带句号。
compose-quick-pgp-problem = { $problem }。

## 发送、撤销发送和发送结果不明的邮件（app/src/outbox.rs）

outbox-queued = 邮件已加入发送队列
outbox-sent = 邮件已发送
outbox-undone = 已撤销发送
outbox-undone-quick = 已撤销发送，回复已放回原会话
outbox-undo = 撤销
outbox-open = 打开
outbox-too-late-sent = 无法撤销：邮件已发送
outbox-too-late-uncertain = 无法撤销：邮件可能已经发送
outbox-too-late-sending = 无法撤销：邮件正在发送
outbox-not-queued = 邮件不在发送队列中
outbox-undo-failed = 无法撤销发送
outbox-record-failed = Sealwax 无法记录你的选择
outbox-already-dealt = 那封邮件已处理
outbox-sending-again = 正在重新发送
outbox-filed-as-sent = 已移至“已发送”
# { $why } 放在冒号后，例如“服务器拒绝接收”。
outbox-failed = 邮件未发送：{ $why }。邮件已退回草稿。
outbox-failed-plain = 邮件未发送，已退回草稿。
# 发送失败的原因，接在“邮件未发送：”之后。
outbox-why-refused-recipients = 服务器拒绝了 { $count } 位收件人
# { $limit } 是服务器的大小上限，如 26.2 MB。
outbox-why-too-large-limit = 邮件超过服务器的大小上限（{ $limit }）
outbox-why-too-large = 邮件超过服务器的大小上限
outbox-why-refused = 服务器拒绝接收
outbox-why-sign-in = 此账户需要重新登录
outbox-why-offline = 无法连接邮件服务器
outbox-why-interrupted = Sealwax 在准备邮件时停止运行
outbox-why-no-gnupg = 无法使用 GnuPG 为邮件签名或加密
outbox-why-own-key-missing = 此发件地址没有密钥
outbox-why-own-key-unusable = 此发件地址的密钥无法用于签名或加密
# 保留设置项 pgp_key 和文件名 accounts.toml。
outbox-why-own-key-several = 此发件地址有多把密钥，请在 accounts.toml 的 pgp_key 中指定一把
outbox-why-missing-keys = 有 { $count } 位收件人缺少加密所需的密钥
outbox-why-choose-key = 需要为一位收件人选择密钥
outbox-why-protect-failed = 无法为邮件签名或加密，可能是取消了口令输入

## 确认邮件是否已发出（横幅和对话框）

outbox-decide-heading = 邮件发出了吗？
outbox-decide-later = 稍后处理
outbox-answer-back-to-drafts = 退回草稿
outbox-answer-was-sent = 确认已发送
outbox-answer-send-again = 重新发送
# { $what } 描述邮件，如“季度报告”（工作账户，今天 14:32）。
outbox-cause-stopped = Sealwax 在发送 { $what } 时停止运行，服务器可能已经收到这封邮件。
outbox-cause-no-reply = Sealwax 发送 { $what } 后未收到服务器回复，服务器可能已经收到这封邮件。
outbox-cause-unreadable-reply = Sealwax 无法读取服务器对 { $what } 的回复，无法确认服务器是否收到了这封邮件。
outbox-cause-unknown = Sealwax 无法确认 { $what } 是否发出。
# { $cause } 是上面的一句完整说明。
outbox-banner = { $cause } 请先查看“已发送”文件夹，或向收件人确认，再决定是否重发。
# { $cause } 是上面的一句完整说明。正文引用三个按钮的名称。
outbox-decide-body =
    { $cause } 请查看“已发送”文件夹，或向收件人确认。

    选择“重新发送”会再发一次这封邮件，收件人可能收到两封。选择“确认已发送”会将邮件移至“已发送”。选择“退回草稿”会打开草稿，供你修改或稍后发送。
# { $subject } 是主题，{ $account } 是账户名称，{ $when } 是时间，如“今天 14:32”。
outbox-subject-quoted = “{ $subject }”
outbox-subject-none = 一封无主题邮件
outbox-described-account-when = { $subject }（{ $account }，{ $when }）
outbox-described-account = { $subject }（{ $account }）
outbox-described-when = { $subject }（{ $when }）
# { $clock } 是时间，如 14:32。{ $day } 是日期。
outbox-when-today = 今天 { $clock }
outbox-when-yesterday = 昨天 { $clock }
outbox-when-day = { $day } { $clock }

## 已发送但“已发送”文件夹中没有副本的邮件（横幅和对话框）

outbox-copy-no-folder = { $what }已发送，但该账户没有“已发送”文件夹，无法保存副本。
outbox-copy-quota = { $what }已发送，但邮箱空间不足，无法保存副本。
outbox-copy-refused = { $what }已发送，但服务器拒绝保存副本。
outbox-copy-unreadable = { $what }已发送，但无法读取这台电脑上保留的副本。
outbox-copy-delayed = { $what }已发送，但副本尚未保存到“已发送”文件夹。
outbox-copy-banner = { $cause }Sealwax 会继续尝试。
outbox-copy-heading = 如何处理这封已发送的邮件？
outbox-copy-body =
    { $cause }收件人不受影响。Sealwax 会保留这封邮件，并每半小时重试一次。

    “重试保存”会立即再试一次，只保存副本，不会重新发送邮件。“保存到文件…”会将副本保存到你选择的位置。“不保留”会从这台电脑删除这封邮件，而且可能没有其他副本。
outbox-copy-try-again = 重试保存
outbox-copy-save = 保存到文件…
outbox-copy-discard = 不保留
outbox-copy-position = 第 { $at } 封，共 { $count } 封
outbox-copy-next = 下一封

## 规则摘要、“应用规则”和垃圾邮件规则的提示与横幅（app/src/rules/text.rs）

# 规则摘要中的条件。{ $field } 是邮件头字段名，{ $operator } 是比较方式，{ $value } 是用户输入的值。
rules-condition-field = { $field } { $operator } { $value }
# { $size } 是大小，如 5 MB。
rules-condition-size-over = 大小超过 { $size }
rules-condition-size-under = 大小小于 { $size }
# { $amount } 是整数。
rules-size-bytes = { $amount } 字节
rules-size-kb = { $amount } KB
rules-size-mb = { $amount } MB
# 规则引用的文件夹在此账户中不存在。{ $name } 是文件夹名称。
rules-folder-missing = { $name }（不存在）

# 规则摘要和编辑器中的字段名。
rules-field-from = 发件人
rules-field-to = 收件人
rules-field-cc = 抄送
rules-field-to-or-cc = 收件人或抄送
rules-field-subject = 主题
rules-field-list-id = List-Id
rules-field-reply-to = Reply-To
rules-field-header = 其他邮件头字段…
rules-field-size = 大小

# 规则摘要和编辑器中的比较方式。
rules-operator-contains = 包含
rules-operator-not-contains = 不包含
rules-operator-is = 等于
rules-operator-is-not = 不等于
rules-operator-begins-with = 开头为
rules-operator-ends-with = 结尾为
rules-operator-matches = 匹配

# 规则摘要中的操作。{ $folder } 是文件夹名称。
rules-action-move-to = 移至 { $folder }
rules-action-copy-to = 复制到 { $folder }
rules-action-mark-read = 标为已读
rules-action-star = 加星标
rules-action-junk = 移至垃圾邮件
rules-action-not-junk = 标为非垃圾邮件
rules-action-delete = 删除
rules-action-stop = 停止

# { $left } 和 { $right } 各为一个条件、一个操作，或已经连在一起的多个条件或操作。
rules-join-and = { $left } 且 { $right }
rules-join-or = { $left } 或 { $right }
rules-join-actions = { $left }，{ $right }
# 规则摘要。{ $conditions } 是条件，{ $actions } 是操作，箭头表示“则”。
rules-summary = { $conditions } → { $actions }
rules-summary-every-message = 所有邮件
rules-summary-nothing = 无操作
rules-unnamed = 未命名规则

# Sieve 脚本错误。{ $line } 和 { $column } 是行列号，{ $message } 是解析器的英文错误信息。
rules-script-error = 第 { $line } 行、第 { $column } 列：{ $message }
rules-problem-file = 无法读取规则文件：文件必须是 UTF-8 文本，且大小不得超过 1 MiB
rules-problem-store = 无法读取邮件存储
# { $account } 是账户名称。
rules-failed-title = 无法运行 { $account } 的规则
# { $problem } 是上面的一句提示，末尾不带句号。
rules-failed-body = { $problem }。修复规则文件后才能运行规则。

# { $folder } 是文件夹名称。
rules-applying = 正在对 { $folder } 应用规则…
rules-applied-none = { $folder } 中没有邮件符合规则
# { $count } 是受规则影响的邮件数。
rules-applied-changed = 规则修改了 { $folder } 中的 { $count } 封邮件
# { $problem } 是上面的一句提示。
rules-applied-failed = 规则未运行。{ $problem }

# 将刚保存的规则应用于收件箱中的已有邮件。{ $name } 是规则名称。
rules-rule-applying = 正在对 { $folder } 应用“{ $name }”…
rules-rule-applied-none = { $folder } 中没有邮件符合“{ $name }”
# { $count } 是移动的邮件数，{ $to } 是目标文件夹。
rules-rule-applied-moved = 已将 { $count } 封邮件从 { $folder } 移至 { $to }
rules-rule-applied-changed = “{ $name }”修改了 { $folder } 中的 { $count } 封邮件
rules-rule-applied-failed = “{ $name }”未运行。{ $problem }
# 用于“已将 3 封邮件从收件箱移至垃圾邮件”等提示。
rules-moved-to-junk = 垃圾邮件
rules-moved-to-trash = 已删除邮件

# 设置垃圾邮件规则后的提示。{ $address } 是发件地址。
rules-listed-always = 今后来自 { $address } 的邮件将移至垃圾邮件
rules-listed-always-already = 已设置将来自 { $address } 的邮件移至垃圾邮件
rules-listed-never = 今后不会将来自 { $address } 的邮件归为垃圾邮件
rules-listed-never-already = 已设置永不将来自 { $address } 的邮件归为垃圾邮件
# 在菜单和命令面板显示的命令名称。{ $address } 是发件地址。
rules-always-junk-from = 始终将来自 { $address } 的邮件移至垃圾邮件
rules-always-junk-from-sender = 始终将此发件人的邮件移至垃圾邮件
rules-never-junk-from = 永不将来自 { $address } 的邮件归为垃圾邮件
rules-never-junk-from-sender = 永不将此发件人的邮件归为垃圾邮件
# { $account } 是账户名称。
rules-dialog-title = { $account } 的规则

## 规则对话框（app/src/rules/dialog.rs）

rules-dialog-rules = 规则
rules-dialog-always-junk = 始终视为垃圾邮件
rules-dialog-always-junk-description = 来自这些发件人的邮件会移至垃圾邮件。
rules-dialog-never-junk = 始终视为非垃圾邮件
rules-dialog-never-junk-description = 如果来自这些发件人的邮件进入垃圾邮件文件夹，会移回收件箱。
# 对话框中各列表的屏幕阅读器名称。
rules-dialog-rules-file = 规则文件
rules-dialog-rules-list = 规则
rules-dialog-always-junk-list = 始终视为垃圾邮件
rules-dialog-never-junk-list = 始终视为非垃圾邮件
rules-dialog-apply-list = 应用规则
rules-dialog-new-rule = 新建规则
rules-dialog-edit-rule = 编辑规则
rules-dialog-unreadable-title = 无法读取规则文件
# { $why } 是不带句号的说明，例如脚本错误。
rules-dialog-unreadable-description = { $why }。请在文件中修复问题，或删除文件以重新开始。
rules-dialog-hand-edited-title = 包含手动编辑的规则
rules-dialog-hand-edited-description = 规则文件包含手写的 Sieve 代码。这些代码会按照文件中的内容和顺序运行，可直接在文件中修改。
rules-dialog-open-file = 打开文件
rules-dialog-apply-title = 应用到文件夹…
rules-dialog-apply-subtitle = 立即对文件夹中的邮件运行这些规则
rules-dialog-empty-title = 暂无规则
rules-dialog-empty-subtitle = 可选择“新建规则”，也可在邮件菜单中选择“从邮件创建规则”以自动填入内容。
rules-dialog-hand-written-title = 手写规则
# { $count } 是手写 Sieve 代码的行数。
rules-dialog-hand-written-lines = 此对话框未显示 { $count } 行 Sieve 代码
rules-dialog-on-or-off = 启用或停用
rules-dialog-move-up = 上移
rules-dialog-move-down = 下移
rules-dialog-edit = 编辑
rules-dialog-delete = 删除
rules-dialog-whole-domain = 此域名下的所有地址
rules-dialog-remove = 移除
rules-dialog-remove-sender = 移除 { $sender }
rules-dialog-add-sender = 添加地址或域名
# { $typed } 是用户输入的内容。
rules-dialog-not-added = { $typed } 无效或已在列表中
# { $name } 是规则名称。
rules-dialog-deleted = 已删除“{ $name }”
rules-dialog-undo = 撤销
rules-dialog-folders = 文件夹
rules-dialog-apply-page-title = 将规则应用到文件夹
rules-dialog-apply-caption = 文件夹中的每封邮件都会按刚收到的邮件来处理。
rules-dialog-changed-outside = 规则文件已在 Sealwax 外部修改，现已显示最新内容
rules-dialog-save-failed = 无法保存规则
rules-dialog-back = 返回

## 规则编辑器（app/src/rules/editor.rs、draft.rs）

rules-editor-name = 名称
rules-editor-conditions = 条件
rules-editor-actions = 操作
# 一行上的三个部分：“如果［满足以下全部／满足以下任一］条件：”，方括号内是菜单中的两个选项。
rules-editor-if = 如果
rules-editor-all = 满足以下全部
rules-editor-any = 满足以下任一
rules-editor-of-the-following = 条件：
rules-editor-all-or-any = 满足全部或任一条件
rules-editor-every = 此规则没有条件，适用于所有邮件。
rules-editor-save = 保存
rules-editor-add-condition = 添加条件
rules-editor-add-action = 添加操作
# 条件行中各控件的屏幕阅读器名称。字段名称和值也用作输入框占位文字。
rules-editor-field = 字段
rules-editor-header-name = 邮件头字段名
rules-editor-operator = 比较方式
rules-editor-value = 值
rules-editor-over-or-under = 大于或小于
rules-editor-is-over = 大于
rules-editor-is-under = 小于
rules-editor-size = 大小
rules-editor-unit = 单位
rules-editor-remove-condition = 移除条件
rules-unit-bytes = 字节
rules-unit-kb = KB
rules-unit-mb = MB
# 操作行中各控件的屏幕阅读器名称。
rules-editor-action = 操作
rules-editor-folder = 文件夹
rules-editor-remove-action = 移除操作
rules-editor-no-folder = 选择文件夹
# “操作”菜单中的选项。
rules-choice-move-to = 移至文件夹
rules-choice-copy-to = 复制到文件夹
rules-choice-mark-read = 标为已读
rules-choice-star = 加星标
rules-choice-junk = 移至垃圾邮件
rules-choice-not-junk = 标为非垃圾邮件
rules-choice-delete = 删除
rules-choice-stop = 停止执行后续规则
# “保存”按钮不可用的原因。显示在编辑区下方和按钮提示中。
rules-problem-no-action = 请添加操作
rules-problem-no-folder = 请为每个移动或复制操作选择文件夹
rules-problem-no-header-name = 请输入邮件头字段名
rules-problem-bad-header-name = 邮件头字段名不能包含空格、冒号或带重音符号的字母
rules-problem-no-value = 请为每个条件输入一个值
rules-problem-bad-size = 请输入整数作为大小

## 主窗口中的规则提示（app/src/rules/mod.rs）

# 规则命令不可用时的提示。
rules-why-closing = Sealwax 正在关闭
rules-why-choose-folder = 请选择一个文件夹
rules-why-folder-gone = 文件夹已不存在
rules-why-no-messages = 此文件夹中没有邮件
rules-why-only-set-up = 只有在 Sealwax 中设置的账户可以使用规则
rules-why-no-list = 当前没有邮件列表
rules-why-select = 请先选择一封邮件
rules-why-not-loaded = 部分所选邮件尚未加载
rules-why-no-sender = 这封邮件没有发件地址
rules-why-many-senders = 这些邮件来自多位发件人
rules-why-many-accounts = 这些邮件分属多个账户
rules-why-no-account = 没有账户配置规则
rules-why-no-junk = 此账户没有垃圾邮件文件夹
rules-why-no-inbox = 此账户没有收件箱
rules-why-not-rules = 这条命令与规则无关
# 无法更新垃圾邮件规则时的提示。{ $address } 是发件地址。
rules-not-listed-unreadable = 无法将 { $address } 加入列表：无法读取规则文件
rules-not-listed-changed = 无法将 { $address } 加入列表：规则文件已在此期间更改
rules-not-listed-unsaved = 无法将 { $address } 加入列表：无法保存规则文件
rules-open-file = 打开文件
rules-undo = 撤销
rules-undone = 已撤销
rules-undo-failed = 无法恢复规则文件
rules-no-engine = 尚未连接邮件引擎
# { $why } 是系统提供的原因。
rules-open-failed = 无法打开规则文件：{ $why }
# 文件夹改名后显示的提示。{ $folder } 是文件夹的旧名称。
rules-rename-not-followed = 无法更新规则文件，移动邮件的规则仍引用旧文件夹名“{ $folder }”

## 快捷键文件 keys.toml 中的错误（ui-model/src/keymap.rs）

# 在“Sealwax 收不到此按键：已被 { $by } 拦截”中使用。
keymap-grabber-input-method = fcitx5 输入法切换
keymap-grabber-unicode-entry = fcitx5 Unicode 输入
keymap-grabber-preedit = fcitx5 内嵌预编辑切换
keymap-grabber-system = 系统
keymap-grabber-window-switching = 窗口切换
keymap-grabber-screenshot = Omarchy 截图
keymap-grabber-screen-recording = Omarchy 录屏
keymap-grabber-virtual-terminals = 虚拟终端切换
# { $layout } 是键盘布局名称。
keymap-layout-us = 美式
keymap-layout-norwegian = 挪威语
# { $name }、{ $first } 和 { $second } 是键盘布局名称。
keymap-layouts-one = { $name }键盘布局
keymap-layouts-two = { $first }和{ $second }键盘布局

# { $key } 是用户在 keys.toml 中填写的快捷键。
keymap-fault-super = “{ $key }”用了 Hyprland 保留的 Super 键
keymap-fault-altgr = “{ $key }”在{ $layout }键盘布局中需要按 AltGr。请选择一个在美式和挪威语键盘布局中都无需 AltGr 的键
keymap-fault-missing = { $layout }键盘布局中没有“{ $key }”
keymap-fault-shifted-symbol = “{ $key }”中的 Shift 会让数字键或符号键输入另一个符号。请直接填写符号名称，例如用 question 表示 ?
keymap-fault-one-key-in-composer = “{ $key }”未使用 Ctrl 或 Alt。写邮件时字母键用于输入，快捷键需要搭配 Ctrl 或 Alt，功能键除外
keymap-fault-grabbed = Sealwax 收不到“{ $key }”：已被 { $by } 拦截
keymap-fault-focus-key = “{ $key }”用于移动键盘焦点或打开菜单
keymap-fault-text-key = “{ $key }”由输入框或邮件编辑器使用，为全局命令绑定此 Ctrl 组合键会使原快捷键失效

# { $name } 是 keys.toml 中的操作名，{ $written } 是文件中的快捷键写法。
# { $hint } 为空，或接在操作名后补充修改建议。
keymap-unknown-action = 未知操作 { $name }{ $hint }
keymap-hint-without-group = ，请省略分组名，写作 { $name }
keymap-not-a-list = { $name } 需要用方括号列出快捷键，例如 { $name } = ["<Control>k"]
# { $found } 是文件中实际出现的值类型。
keymap-not-a-string = 快捷键应写成带引号的字符串，如 "e" 或 "<Control>e"。当前值类型为 { $found }
keymap-not-a-key = “{ $written }”不是有效的快捷键。有效写法包括 e、<Shift>i、<Control>r、F5 或 g i
keymap-too-many-keys = “{ $written }”含有超过两个按键。按键序列由两个键组成，例如 g i
keymap-listed-twice = { $name } 重复列出了“{ $written }”
# { $owner } 是命令名称，{ $line } 是文件行号。
keymap-taken-line = “{ $written }”已在第 { $line } 行绑定到“{ $owner }”
keymap-taken-list-key = “{ $written }”是邮件列表中“{ $title }”专用的快捷键。请选择其他按键
keymap-taken = “{ $written }”已绑定到“{ $owner }”（{ $name }）。请先用 { $name } = [] 解除绑定
keymap-prefix-starts-with = “{ $written }”以“{ $first }”开头，而该键已绑定到“{ $owner }”（{ $name }）。单键快捷键不能同时用作序列的首键
keymap-prefix-sequence = “{ $written }”是“{ $owner }”的快捷键序列“{ $sequence }”（{ $name }）的首键。请选择其他按键
keymap-only-f-keys = { $name } 只绑定了功能键。许多键盘在未按 Fn 时会把功能键当作媒体键，请添加一个不含功能键的快捷键
# { $layouts } 表示美式键盘布局或美式和挪威语键盘布局。
keymap-no-unshifted = { $name } 的所有快捷键在{ $layouts }中都需要按 Shift 才能输入对应符号。请添加一个无需 Shift 的快捷键，例如单个字母或 Ctrl 组合键

# keys.toml 中的错误无法定位到行号时使用。{ $action } 是操作名，{ $problem } 是上面的一句提示。
keymap-problem-key = { $action }：{ $problem }
keymap-problem-taken = { $action }：“{ $key }”也被绑定到“{ $other }”
keymap-problem-taken-list = { $action }：“{ $key }”也是邮件列表中“{ $other }”专用的快捷键
keymap-problem-prefix = { $action }：“{ $key }”和“{ $other }”的快捷键“{ $other_key }”以同一个键开头
keymap-problem-only-f-keys = { $action } 只绑定了功能键
keymap-problem-no-unshifted = { $action } 在{ $layouts }中没有无需 Shift 的快捷键

## Search suggestions (ui-model/src/search_hints.rs): what each operator and value finds

search-hint-operator-from = 发件人的姓名或地址
search-hint-operator-to = 收件人的姓名或地址
search-hint-operator-subject = 邮件主题中的词语
search-hint-operator-sender = 来自此确切地址的邮件
search-hint-operator-domain = 来自指定域名及其子域名的邮件
search-hint-operator-has = 带附件的邮件
search-hint-operator-is = 未读、已读、加星标或订阅邮件
search-hint-operator-before = 指定日期之前发送的邮件
search-hint-operator-after = 在指定日期当天或之后发送的邮件
# What the values of has: and is: find.
search-hint-value-attachment = 带附件的邮件
search-hint-value-unread = 未读邮件
search-hint-value-read = 已读邮件
search-hint-value-starred = 加星标的邮件
search-hint-value-subscription = 新闻通讯及其他可退订的邮件
# The days suggested after after: (today, a week, a month, a year back) and what each finds.
search-hint-after-today = 今天
search-hint-after-week = 最近 7 天
search-hint-after-month = 最近一个月
search-hint-after-year = 最近一年
# The same after before:.
search-hint-before-today = 今天之前
search-hint-before-week = 一周前
search-hint-before-month = 一个月前
search-hint-before-year = 一年前
# How a day is typed. { $example } is a search such as "before:2026-10-01", never translated.
search-hint-day-format = 指定日期，例如 { $example }

## The signature dialog (Signature… on an account)

# { $account } is the account's name. The dialog's title.
signature-dialog-title = { $account } 的签名
signature-preview-title = 预览
# Under the Preview heading. “-- ” is the line that separates a signature from the message.
signature-preview-description = 查看发送后签名在浅色和深色邮件中的样式，签名位于“-- ”分隔线下方
# The name screen readers read for the preview of the signature.
signature-preview-label = 签名预览
# A row choosing which of the account's addresses the signature is for.
signature-from = 发件人
# The labels of the signature's entry fields.
signature-field-name = 姓名
signature-field-title = 职务
signature-field-company = 公司
signature-field-address = 地址
signature-field-phone = 电话
signature-field-email = 邮箱
signature-field-website = 网站
signature-group-you = 个人信息
signature-group-picture = 图片
signature-group-contact = 联系方式
signature-group-social = 社交链接
signature-group-social-hint = 输入网址，每个链接都会显示为可点击的图标
signature-picture-title = 照片或标志
signature-picture-hint = 支持 PNG、JPEG 或 GIF，最大 1 MB
# A button that opens a file chooser.
signature-picture-choose = 选择…
signature-picture-remove = 移除
signature-picture-too-large = 图片超过 1 MB，请选择较小的图片
signature-picture-not-image = 文件须为 PNG、JPEG 或 GIF 格式，请重新选择
signature-picture-unreadable = 无法读取该文件
# The file chooser's filter and title.
signature-picture-filter = PNG、JPEG 或 GIF
signature-picture-chooser = 选择图片
signature-round-title = 圆形裁剪
signature-round-hint = 仅将个人照片裁成圆形，标志保持原样
signature-remove = 移除签名
signature-empty = 填写至少一项信息或添加一张图片后，即可保存签名。
# A notification. { $address } is the email address the signature belongs to.
signature-saved = 签名已保存。从 { $address } 新写的邮件会附上此签名
# The reason in the notification below when the work stopped without an error of its own.
signature-save-lost = 无法保存签名
signature-remove-lost = 无法移除签名
# A notification. { $reason } is the error's text.
signature-save-failed = 无法保存签名：{ $reason }
# A notification. { $address } is the email address the signature belonged to.
signature-removed = 已移除 { $address } 的签名。相关文件仍保存在签名文件夹中
# A notification. { $reason } is the error's text.
signature-remove-failed = 无法移除签名：{ $reason }

## Start at Login (the main menu's toggle)

# Shown by the desktop's Background portal when it asks whether Sealwax may run in the background.
autostart-background-reason = 关闭窗口后，Sealwax 仍会同步邮件并发送新邮件通知。
# The heading of the question before the entry that starts Sealwax at login is written.
autostart-question-title = 登录时启动 Sealwax？
autostart-flatpak-question =
    登录后，Sealwax 会在后台启动，立即同步邮件并通知你有新邮件。像平时一样打开 Sealwax 即可显示窗口。

    Sealwax 会向桌面环境请求在登录时启动。桌面环境可能还会请你确认。

    如需撤销，请关闭“登录时启动”。
autostart-unavailable-title = 当前环境不支持登录时启动
autostart-unavailable-body = Sealwax 的 Flatpak 版只能通过桌面环境的 Background portal 在登录时启动，Hyprland 的 portal 未提供此功能。在 Omarchy 上，可以使用 Sealwax 自带的软件包实现登录时启动。设置未更改。
# The question's text when Sealwax is installed. { $path } is the file Sealwax writes;
# { $program } and { $option } are the command and option it runs (not translated).
autostart-question-installed =
    登录后，Sealwax 会在后台启动，立即同步邮件并通知你有新邮件。像平时一样打开 Sealwax 即可显示窗口。

    Sealwax 将写入 { $path }，用于运行“{ $program } { $option }”。其他设置保持不变。

    如需撤销，请关闭“登录时启动”或删除该文件。
# The same question when the running Sealwax is not the installed one. { $option } is an option (not translated).
autostart-question-build =
    登录后，Sealwax 会在后台启动，立即同步邮件并通知你有新邮件。像平时一样打开 Sealwax 即可显示窗口。

    Sealwax 将写入 { $path }，用于以 { $option } 参数运行当前构建版本。其他设置保持不变。

    如需撤销，请关闭“登录时启动”或删除该文件。
# Added to the end of the question when Sealwax runs from a build outside the program path.
autostart-note-development = 这是开发版本。启动项会从当前位置运行它，移走或删除后启动项即失效。
autostart-note-other = 当前运行的 Sealwax 位于安装目录之外。启动项会从当前位置运行它，移走或删除后启动项即失效。
# Notifications. Their wording is the state the setting is in now.
autostart-turned-off = Sealwax 不会在登录时启动
autostart-turned-on = Sealwax 将在登录时启动
autostart-already-on = Sealwax 已设为登录时启动
# { $path } is a file; { $error } the system's reason.
autostart-delete-failed = 无法删除 { $path }：{ $error }
autostart-write-failed = 无法写入 { $path }：{ $error }
autostart-turn-off-failed = 无法关闭“登录时启动”
autostart-turn-on-failed = 无法开启“登录时启动”
autostart-path-unwritable = 无法将 Sealwax 的路径写入启动项
autostart-desktop-refused = 桌面环境未授权 Sealwax 在登录时启动
autostart-desktop-failed = 桌面环境无法更改登录启动设置
autostart-close = 关闭
# The question's confirming button.
autostart-start = 登录时启动

## Make Sealwax the Default Mail App… (the main menu)

# What the desktop's handler is when there is none; part of { $now } and { $still } below.
default-app-none = 无
# An error. { $ours } is a desktop entry's file name.
default-app-gone = { $ours } 已卸载
default-app-question-title = 将 Sealwax 设为默认邮件应用？
# { $mime } is the content type for mailto: links, { $ours } Sealwax's desktop entry, { $list } the file
# changed, { $now } the app that opens mailto: links now, { $command } the command that undoes it.
default-app-question-undo-command =
    在浏览器或其他应用中点击以 mailto: 开头的链接时，Sealwax 会打开写邮件窗口。

    Sealwax 会在 { $list } 中将 { $mime } 的处理程序设为 { $ours }（当前为 { $now }）。其他设置保持不变。

    如需撤销，请运行 { $command }。
# The same when no app handles mailto: links now; the undo is to remove a line from { $list }.
default-app-question-undo-line =
    在浏览器或其他应用中点击以 mailto: 开头的链接时，Sealwax 会打开写邮件窗口。

    Sealwax 会在 { $list } 中将 { $mime } 的处理程序设为 { $ours }（当前为 { $now }）。其他设置保持不变。

    如需撤销，请删除 { $list } 中 [Default Applications] 下的 { $mime } 一行。
default-app-already-title = Sealwax 已是默认邮件应用
# { $ours } is Sealwax's desktop entry.
default-app-already-body = 桌面环境会用 { $ours } 打开 mailto: 链接。设置未更改。
default-app-development-title = 开发版本无法设为默认邮件应用
default-app-development-body = 当前为开发版本，缺少桌面启动项 { $ours }，因此桌面环境无法调用它来打开 mailto: 链接。请安装 Sealwax 软件包，再在已安装的版本中执行此操作。设置未更改。
default-app-missing-title = 目前无法将 Sealwax 设为默认邮件应用
default-app-missing-body = Sealwax 的桌面启动项 { $ours } 尚未安装，因此桌面环境无法启动 Sealwax 来打开 mailto: 链接。安装 Sealwax 软件包时会一并安装该启动项。设置未更改。
default-app-flatpak-title = 在系统设置中选择 Sealwax
# { $command } is a terminal command, not translated.
default-app-flatpak-body =
    Sealwax 的 Flatpak 版无法直接更改桌面环境的默认应用。请在系统设置中将邮件应用设为 Sealwax（GNOME：设置 → 应用 → 默认应用；KDE：系统设置 → 默认应用），或在终端运行以下命令：

    { $command }

    设置未更改。
# Notifications and buttons.
default-app-lookup-failed = 无法查询默认邮件应用
default-app-make = 设为默认
default-app-now = 已将 Sealwax 设为默认邮件应用
default-app-failed = 无法设置默认邮件应用
default-app-close = 关闭
default-app-elsewhere-title = 桌面环境仍使用其他应用打开 mailto: 链接
# { $mime } is the content type for mailto: links, { $list } a file, { $still } the app that
# still opens them.
default-app-elsewhere-body = 已在 { $list } 中将 { $mime } 的处理程序设为 Sealwax，桌面环境仍报告使用 { $still }。桌面环境专用的列表（例如 ~/.config/hyprland-mimeapps.list）可能优先指定了其他应用。
default-app-failed-title = 无法将 Sealwax 设为默认邮件应用

## Contact Support and About (the Help menu)

support-heading = 联系支持
support-body = 给 Sealwax 支持团队写封邮件，说明实际遇到的情况和预期结果。下方的信息包含 Sealwax 的版本和运行环境，有助于排查问题，其中没有邮件或账户信息。用户指南解答了许多常见问题。
# Shown when no account is set up to write from.
support-body-no-account = 请通过网页版邮箱或其他邮件应用联系 Sealwax 支持团队，说明实际遇到的情况和预期结果。将下方的地址和信息复制到邮件中。这些信息只包含 Sealwax 的版本和运行环境。用户指南解答了许多常见问题。
# Dialog buttons.
support-close = 关闭
support-user-guide = 用户指南
support-write = 给支持团队写邮件
# Buttons that copy the support address and the details; the button then reads support-copied.
support-copy-address = 复制地址
support-copy-details = 复制详细信息
support-copied = 已复制
# Announced to screen readers after a copy.
support-address-copied = 已复制支持团队的邮箱地址
support-details-copied = 已复制详细信息
# The About dialog: a short description of the app, under its name.
support-about-comments = 快速、以键盘操作为主的邮件客户端

## Check for Updates (the Help menu)

# The dialog's heading while it asks, and its text.
updates-checking = 正在检查更新…
updates-asking = 正在向 GitHub 查询 Sealwax 的最新版本。
updates-failed-title = 无法检查更新
updates-offline = 无法连接到托管 Sealwax 发行版本的 GitHub。请检查网络连接后重试。
updates-timeout = GitHub 响应超时。请稍后重试。
updates-certificate = 无法验证到 GitHub 的连接，已忽略其响应。这可能由网络拦截加密连接引起。
updates-busy = GitHub 正在限制来自当前网络的请求。请一小时后重试。
updates-no-release = GitHub 上没有可供比较的 Sealwax 发行版本。
updates-unreadable = 无法读取 GitHub 的响应。请稍后重试。
updates-latest-title = 已是最新版本
# { $running } is the version of this Sealwax, such as 1.6.6.
updates-latest-body = Sealwax { $running } 是最新发行版本。
# { $latest } is the newest release's version; this Sealwax is newer than it.
updates-ahead-body = 当前运行的 Sealwax { $running } 比最新发行版本 { $latest } 更新。
# { $latest } is the new version, such as 1.7.0.
updates-available-title = Sealwax { $latest } 已发布
# { $running } is this Sealwax's version; { $key } is the key that quits Sealwax, such as Ctrl+Q.
updates-available-body-key = 当前版本为 { $running }。如需更新，请复制此命令，粘贴到终端并按 Enter，然后按提示输入电脑的登录密码。更新后，在 Sealwax 中按 { $key } 退出，再重新打开。邮件、账户和设置都会保留。
# The same when Quit has no key.
updates-available-body-menu = 当前版本为 { $running }。如需更新，请复制此命令，粘贴到终端并按 Enter，然后按提示输入电脑的登录密码。更新后，在 Sealwax 菜单中选择“退出”，再重新打开。邮件、账户和设置都会保留。
updates-close = 关闭
# The button that copies the update command; it then reads updates-copied.
updates-copy = 复制命令
updates-copied = 已复制
# Announced to screen readers after the copy.
updates-command-copied = 已复制更新命令
updates-now-body = 当前版本为 { $running }。“立即更新”会下载并安装新版本，电脑会要求输入密码。之后 Sealwax 会自动重新启动。邮件、账户和设置都会保留。
updates-now = 立即更新
updates-terminal = 改为在终端中更新
updates-updating-title = 正在更新到 Sealwax { $latest }
updates-downloading = 正在下载更新。可以关闭此窗口，更新会继续进行，完成后 Sealwax 会重新启动。
updates-downloaded = { $received } / { $total }
updates-installing = 正在安装。电脑要求时请输入密码。
updates-cancel = 取消更新
updates-installed-title = Sealwax { $latest } 已安装
updates-restarting = Sealwax 正在重新启动。
updates-restart-ask = Sealwax 需要重新启动才能使用新版本。正在编写的草稿会先保存，并在重启后重新打开；正在进行的备份或恢复会停止。
updates-restart = 立即重启
updates-later = 稍后
updates-not-installed-title = Sealwax { $latest } 未安装
updates-try-again = 重试
updates-now-unavailable = 此 Sealwax 无法自行安装更新。请改为在终端中更新。
updates-now-missing = 该发行版本没有可供“立即更新”安装的文件。请改为在终端中更新。
updates-now-disk = 无法在此电脑上保存下载的文件。请确认磁盘未满后重试。
updates-now-unverified = 下载文件的签名与 Sealwax 的发布密钥不符，因此未安装任何内容。请稍后重试；如果再次发生，请联系 Sealwax 支持。
updates-now-dismissed = 未输入密码，因此未安装任何内容。
updates-now-not-allowed = 电脑不允许此次安装。请改为在终端中更新。
updates-now-not-newer = 已安装此版本或更新的版本。请退出 Sealwax 并重新打开以使用新版本。
updates-now-busy = 另一个安装或系统更新正在进行。请等它完成后重试。
updates-now-failed = pacman 无法安装。请改为在终端中更新，终端会显示原因。

## Settings files (Preferences…, Customize Shortcuts…): notifications

# { $file } is a file name such as config.toml; { $error } the system's reason.
preferences-unreadable = 无法读取 { $file }：{ $error }
# { $file } is a file name; { $first } describes its first mistake; { $others } is how many more
# mistakes there are (0 or more).
preferences-not-applied = 未应用 { $file }：{ $first }{ $others ->
    [0] { "" }
   *[other] （另有 { $others } 处错误）
}
preferences-create-failed = 无法创建 { $file }：{ $error }
preferences-created = 已创建 { $file }，所有默认选项均已注释。保存文件后，Sealwax 会应用其中的设置
preferences-opened = 已打开 { $file }。保存文件后，Sealwax 会应用其中的设置
# { $path } is the file's whole path.
preferences-open-failed = 无法打开 { $path }：{ $error }

## GnuPG: Sign Message and Encrypt Message (shown in the composer)

# Why Sign and Encrypt can't be used here: the tooltip of the disabled commands.
pgp-unavailable-flatpak = Sealwax 的 Flatpak 版无法访问你的 GnuPG 密钥环
pgp-unavailable-install = 安装 GnuPG 后即可签名或加密
pgp-list-failed = GnuPG 无法列出你的密钥
pgp-export-failed = GnuPG 无法导出你的密钥
# { $from } is the sender's email address.
pgp-own-key-missing = 你的 GnuPG 密钥环中没有 { $from } 的私钥
pgp-own-key-unusable = { $from } 的密钥无法用于签名或加密
# pgp_key and accounts.toml are a setting and a file name: not translated.
pgp-own-key-several = { $from } 有多个密钥，请在 accounts.toml 的 pgp_key 中指定要使用的密钥
# A notification when sending stops. { $reason } is one of the pgp-reason- messages or
# pgp-own-key- messages, which continue the sentence.
pgp-not-sent = 未发送：{ $reason }
# These continue "Not sent: " (and stand alone under the composer's fields); in English they
# begin in lower case. { $addresses } are email addresses, separated by commas.
pgp-reason-flatpak = Sealwax 的 Flatpak 版无法访问你的 GnuPG 密钥环
pgp-reason-install = 安装 GnuPG 后即可签名或加密
pgp-reason-missing = 缺少 { $addresses } 的加密密钥。请将密钥导入 GnuPG，或关闭加密后发送
pgp-choose = 选择 { $addresses } 的密钥
# Lines under the composer's fields while Encrypt is on. { $addresses } are email addresses.
pgp-unverified = 尚未验证 { $addresses } 的密钥。请向收件人核对密钥指纹
pgp-several-keys = { $addresses } 有多个密钥，发送时请选择要使用的密钥
pgp-no-key-line = 缺少加密密钥：{ $addresses }

## The account assistant: what it says about a failed sign-in, a failed check and what it found
## (app/src/setup/text.rs)

# Names of the servers, which start the sentences below as { $server }.
setup-server-imap = 收件服务器（IMAP）
setup-server-smtp = 发件服务器（SMTP）
setup-server-pop3 = 收件服务器（POP3）
# Stand in for the provider's name when it isn't known: at the start of a sentence, in the
# middle of one, and after "Start" (a provider's Bridge program).
setup-this-provider = 此邮件服务商
setup-your-provider = 你的邮件服务商
setup-the-provider = 邮件服务商

# Wrong password: a title above its explanation. { $server } is one of the setup-server- messages;
# { $provider } the provider's name, or setup-this-provider.
setup-wrong-login-title = 用户名或密码错误
setup-wrong-login-app-password = { $server } 拒绝了登录。{ $provider } 要求使用应用专用密码。
setup-wrong-login = { $server } 拒绝了登录。请核对用户名和密码后重试。
setup-app-password-required-title = 服务器要求提供应用专用密码
setup-app-password-required = { $provider } 允许邮件应用使用应用专用密码登录。请先在账户中启用两步验证，再为 Sealwax 创建应用专用密码并填在这里。
setup-pop3-off-title = 此账户未启用 POP3
# { $provider } is the provider's name, or setup-your-provider.
setup-pop3-off = 请在 { $provider } 的网页设置中启用 POP3 后重试。
setup-imap-off-title = 此账户未启用 IMAP
setup-imap-off = 请在 { $provider } 的网页设置中启用 IMAP 后重试。
setup-smtp-off-title = 此账户已禁用邮件发送
setup-smtp-off = { $server } 提示，此邮箱或所属组织已关闭邮件应用发送邮件所需的 SMTP AUTH。请让组织管理员启用后重试。
setup-oauth-only-title = 此服务器仅支持通过浏览器登录
setup-oauth-only = { $server } 不接受邮件应用提供的密码。Sealwax 仅支持通过浏览器登录 Microsoft 账户。
setup-declined-title = 登录请求被拒绝
setup-declined = Microsoft 拒绝了 Sealwax 的登录请求。请重新登录并授权 Sealwax。如果使用工作账户，可能需要组织管理员先行批准。
setup-no-tls-title = 无法建立安全连接
# { $host } is a server name; { $port } a port number.
setup-no-tls = { $host } 的 { $port } 端口未提供 TLS 或 STARTTLS。Sealwax 只通过加密连接发送密码。请检查下方的服务器、端口及安全设置。
setup-cert-title = 服务器证书不受信任
setup-cert-loopback = { $host } 位于这台电脑上。Sealwax 只会在你信任该服务器证书后登录。请再次检查设置以查看证书。
setup-cert = Sealwax 无法验证 { $host } 提供的证书。请核对服务器名称。若名称正确，请向邮件服务商咨询证书问题。
setup-unreachable-title = 无法连接到服务器
setup-unreachable = { $host } 的 { $port } 端口没有响应。请核对服务器名称和端口，并检查网络连接。
setup-timeout-title = 服务器响应超时
setup-timeout = 等待 { $host } 响应超时。请检查网络连接后重试。
setup-no-uidl-title = 此 POP3 服务器无法追踪邮件
# UIDL is a POP3 command's name: not translated.
setup-no-uidl = { $server } 不支持 UIDL，无法为邮件提供持久的唯一标识。Sealwax 每次检查都会重新下载所有邮件，也无法在服务器上保留邮件。如果服务商支持 IMAP，请使用 IMAP。
setup-busy-title = 邮箱忙
setup-busy = { $server } 提示邮箱正在使用，或要求两次登录之间间隔一段时间。可能有其他邮件应用正在下载邮件。请关闭该应用，或等几分钟再试。
setup-refused-title = 服务器拒绝登录
setup-refused-pop3 = { $server } 返回了 Sealwax 无法识别的错误。这可能是其他邮件应用同时从此邮箱下载邮件所致。请关闭该应用，检查下方设置后重试。
setup-refused = { $server } 返回了 Sealwax 无法识别的错误。请检查下方设置，或稍后重试。
setup-not-microsoft-title = 此账户的服务器不属于 Microsoft
setup-not-microsoft = 此账户保存的 { $server } 不属于 Microsoft。Sealwax 只会向 Microsoft 的服务器提交 Microsoft 登录凭据。请移除此账户后重新添加，Sealwax 会使用登录时通过验证的服务器。

# After a browser sign-in with Microsoft failed.
setup-signin-timeout-title = 登录超时
setup-signin-timeout = 等待浏览器或 Microsoft 服务器响应超时。请检查网络连接后重新登录。
setup-signin-not-accepted-title = 邮件服务器拒绝了此登录
setup-signin-not-accepted = { $server } 拒绝了登录。请使用此地址所属的 Microsoft 账户重新登录。
setup-signin-refused-title = 服务器拒绝了此登录
setup-signin-refused = { $server } 拒绝了 Microsoft 登录。请重新登录。如果问题持续，可能是该账户禁止邮件应用访问。若是工作账户，可请组织管理员更改设置。
# { $provider } is the provider's name, "Outlook.com" when it isn't known.
setup-signin-imap-off = 请在 { $provider } 的设置中启用 IMAP，或请组织管理员启用，然后重新登录。
setup-signin-smtp-off = { $server } 提示，Microsoft 365 已为此邮箱或所属组织关闭邮件应用发送邮件所需的 SMTP AUTH。请让组织管理员为你的邮箱启用此功能，然后重新登录。
setup-signin-unreachable-title = 无法连接到 Microsoft
setup-signin-unreachable = Microsoft 的服务器没有响应。请检查网络连接后重新登录。
setup-signin-no-tls = { $server } 未提供安全连接。Sealwax 只会通过安全连接登录。请检查网络后重新登录。
setup-signin-cert = Sealwax 无法验证 { $server } 提供的证书。这可能由网络检查加密连接引起。请换一个网络后重新登录。
setup-signin-failed-title = 登录失败
setup-signin-failed = { $server } 返回了 Sealwax 无法识别的错误。请重新登录，或稍后再试。
setup-signin-keyring-title = 无法保存登录凭据
setup-signin-keyring = 密钥环拒绝保存登录凭据。请确认 gnome-keyring 等 Secret Service 服务正在运行，然后重新登录。

# The Microsoft account signed in with isn't the address typed: a choice of which to send from.
setup-identity-title = 登录地址与输入的地址不同
# { $signed_in } and { $typed } are email addresses.
setup-identity-body = 你用 { $signed_in } 登录了 Microsoft，邮件将从 { $typed } 发出。Microsoft 会拒绝未经授权的发件地址。仅当 { $typed } 是你有权发信的别名或共享邮箱时，才保留该地址。
# The two buttons of that choice. { $address } is an email address.
setup-send-from = 从 { $address } 发信
setup-keep-address = 保留 { $address }

# A note under "Waiting for the browser…" after a minute.
setup-still-waiting = 仍在等待 Microsoft。如果浏览器显示“需要管理员批准（Need admin approval）”，请先让组织批准 Sealwax。详情见用户指南。
setup-microsoft-unavailable = 当前的 Sealwax 构建版本尚不支持 Microsoft 登录。
# client_id, [oauth.microsoft] and config.toml are a setting and a file: not translated.
setup-microsoft-client-id-hint = 需要 Microsoft 客户端 ID。请通过“偏好设置”打开 config.toml，在 [oauth.microsoft] 下设置 client_id。注册方法请参阅 docs/OAUTH-SETUP.md。
# delete_after_days and accounts.toml are a setting and a file: not translated.
setup-pop3-note = Sealwax 将新邮件下载到这台电脑上的文件夹，同时在服务器上保留邮件。如需在指定天数后删除服务器上的邮件，请在 accounts.toml 中设置 delete_after_days。

# A notification. { $name } is the account's name.
setup-signed-in-again = { $name } 已重新登录
setup-password-accepted = { $name } 的密码已通过验证

# After a password typed again was refused.
setup-wrong-password-title = 密码错误
setup-wrong-password-app-password = { $server } 拒绝了密码。{ $provider } 要求使用应用专用密码。
setup-wrong-password = { $server } 拒绝了密码。请核对后重试。如果你已在服务商处更改密码，请输入新密码。
setup-oauth-only-again = { $server } 已停止接受邮件应用提供的密码。Sealwax 仅支持通过浏览器登录 Microsoft 账户。
setup-again-no-tls = { $host } 的 { $port } 端口未提供安全连接。Sealwax 只通过安全连接发送密码。请检查网络后重试。
setup-again-cert = Sealwax 无法验证 { $host } 提供的证书。这可能由网络检查加密连接引起。请换一个网络后重试。
setup-again-unreachable = { $host } 的 { $port } 端口没有响应。请检查网络连接后重试。
setup-password-not-saved-title = 密码未保存
setup-password-not-saved = { $server } 或密钥环返回了 Sealwax 无法识别的错误。请重试，或稍后再试。

# When no server settings were found. { $provider } is a provider's name; { $domain } the part of
# the address after the @.
setup-unsupported-title = { $provider } 不支持邮件应用
setup-unsupported = { $provider } 不提供 IMAP，邮件应用无法连接。请用 { $provider } 自己的应用访问此邮箱。
setup-no-mail-title = { $domain } 不接收邮件
setup-no-mail = 此域名声明不接收邮件。请检查地址有无拼写错误。
setup-not-found-title = 未找到 { $domain } 的设置
setup-not-found = 请从邮件服务商的帮助页面复制服务器设置。
# The mail engine isn't running.
setup-no-engine-title = 未连接到邮件引擎
setup-no-engine = 当前的 Sealwax 构建版本尚未接入邮件引擎，无法查找或验证账户设置。
# Why saving an account failed. accounts.toml is a file name.
setup-keyring-title = 无法保存密码
setup-keyring = 密钥环拒绝保存密码。请确认 gnome-keyring 等 Secret Service 服务正在运行，然后重试。
setup-save-failed-title = 无法保存账户
setup-settings-file = Sealwax 无法写入 accounts.toml。请确认其设置文件夹可写后重试。
setup-store = 本地邮件存储出错。请重试。如果问题持续，请查看日志。
setup-save-missing = 保存账户时出错。请重试。
setup-exists-title = 此账户已添加
setup-exists = Sealwax 中已有使用此地址的账户。
setup-expired-title = 登录已过期
setup-expired = 请重新登录 Microsoft 后再添加账户。

# The list of places the assistant looks for server settings. { $domain } is the part of the
# address after the @.
setup-source-preset = 内置服务商列表
setup-source-autoconfig = { $domain } 自动配置（autoconfig）
setup-source-ispdb = Mozilla 服务商列表
setup-source-mx = DNS（MX）
setup-source-srv = DNS（SRV）
setup-source-probe = 常见服务器名称
# The found settings card: how the username is formed.
setup-username-address = 用户名：完整邮箱地址
setup-username-local-part = 用户名：邮箱地址中 @ 前的部分
setup-username-other = 用户名：由邮件服务商提供
# { $provider } is a provider's name.
setup-confirm-note-provider = 已通过负责此域名邮件的 { $provider } 找到设置。请在登录前核对用户名。
setup-confirm-note = 已通过域名的邮件主机找到设置。请在登录前核对用户名。
setup-app-password-hint = { $provider } 要求使用应用专用密码。
# The password field's label for a provider reached through its Bridge program on this computer,
# and its hint. { $provider } is the provider's name, or setup-the-provider.
setup-bridge-password = Bridge 密码
setup-bridge-hint = 请在这台电脑上启动 { $provider } Bridge，然后输入 Bridge 为此地址显示的密码。{ $provider } 账户的密码在此处无效。
setup-enable-imap-hint = 请先在 { $provider } 的设置中启用 IMAP。
# The step that asks whether to trust a certificate of a server on this computer.
setup-certificate-title = 信任此服务器的证书？
setup-trust = 信任并登录
setup-dont-trust = 不信任
# { $host } is a server name; { $port } a port number.
setup-certificate-imap = 收件服务器（IMAP）{ $host } 在这台电脑的 { $port } 端口上运行，系统不信任其证书。Proton Mail Bridge 等程序会自行生成证书。如果你在本机运行这类程序，可以信任此证书。Sealwax 只会为这台服务器接受此证书。
setup-certificate-pop3 = 收件服务器（POP3）{ $host } 在这台电脑的 { $port } 端口上运行，系统不信任其证书。Proton Mail Bridge 等程序会自行生成证书。如果你在本机运行这类程序，可以信任此证书。Sealwax 只会为这台服务器接受此证书。
setup-certificate-smtp = 发件服务器（SMTP）{ $host } 在这台电脑的 { $port } 端口上运行，系统不信任其证书。Proton Mail Bridge 等程序会自行生成证书。如果你在本机运行这类程序，可以信任此证书。Sealwax 只会为这台服务器接受此证书。

## The account assistant's screens (app/src/setup/view.rs)

# The checking mark's name for screen readers, and the words in the list of sources.
setup-checking = 正在检查
setup-state-checking = 正在检查…
setup-state-found = 已找到
setup-state-no-match = 无匹配项
setup-state-not-used = 未使用
setup-state-checked = 已检查
# Short words after the "Server check" row.
setup-check-passed = 已通过
setup-check-next = 待检查
setup-server-check = 检查服务器
# Captions of the manual fields; the screen reader's names follow (Port and Security alone
# are the captions, so each server's gets its own name).
setup-imap-server = IMAP 服务器
setup-smtp-server = SMTP 服务器
setup-pop3-server = POP3 服务器
setup-imap-port = IMAP 端口
setup-imap-security = IMAP 安全设置
setup-smtp-port = SMTP 端口
setup-smtp-security = SMTP 安全设置
setup-pop3-port = POP3 端口
setup-pop3-security = POP3 安全设置
setup-port = 端口
setup-security = 安全设置
setup-incoming-mail = 收件
# A button that opens Contact Support, under a problem.
setup-help = 联系 Sealwax 支持团队
# The name field's placeholder: what the account's name is for.
setup-label-placeholder = 显示在侧栏中
setup-name-placeholder = 显示给邮件收件人
setup-caption = 添加账户
# The same place when an account that stopped working is signed in again.
setup-caption-again = 重新登录
setup-email-address = 邮箱地址
setup-your-name = 你的姓名
setup-account-name = 账户名称
setup-colour = 颜色
setup-microsoft-title = 使用 Microsoft 登录
setup-microsoft-button = 使用 Microsoft 登录
setup-microsoft-note = 浏览器会打开 Microsoft 的登录页面。Sealwax 只会将登录令牌保存在密钥环中，全程无法看到你的密码。
# The spinner's name for screen readers, and the text beside it.
setup-waiting = 正在等待
setup-waiting-label = 正在等待浏览器…
setup-open-again = 重新打开登录页面
setup-microsoft-footnote = Outlook.com 和 Microsoft 365 只允许邮件应用通过 Microsoft 登录。
setup-microsoft-unavailable-tooltip = 此构建版本暂不支持
setup-fingerprint = SHA-256 指纹
setup-username = 用户名
setup-password = 密码
setup-app-password = 应用专用密码
# The heading of the manual step, and the link that opens it.
setup-manual-caption = 手动设置
setup-manual-link = 手动设置
setup-back = 返回
setup-next = 下一步
setup-sign-in = 登录
setup-check-settings = 检查设置
# The assistant's close button: its tooltip and name.
setup-close = 取消（Escape）
# The heading and the line under it on each screen.
setup-heading-address = 输入邮箱地址
setup-looking-up = 正在查找邮件服务商…
setup-checking-login = 正在向服务器验证登录信息…
setup-saving = 正在保存账户…
setup-finds-settings = Sealwax 会自动查找服务器设置。
setup-signin-again-note = 已有邮件会保留。登录后将恢复同步。
# { $provider } is the provider's name, "Microsoft" when it isn't known.
setup-microsoft-account = { $provider } 账户
setup-password-again-note = 服务器已拒绝 Sealwax 保存的密码。请重新输入密码以恢复同步。
setup-blocked-title = 无法添加此地址
setup-identity-heading = 核对发件地址
setup-certificate-heading = 本机服务器
setup-manual-note = 请从邮件服务商的帮助页面复制服务器设置。
setup-failed-title = 无法登录

## What to fix in a field of the account assistant (app/src/setup/form.rs)

setup-not-sendable = Sealwax 暂时无法从此地址发信：@ 前只能包含英文字母、数字及 . _ + - 等符号
# name@example.test is an example address.
setup-invalid-address = 请输入格式类似 name@example.test 的邮箱地址。
setup-invalid-pop3-host = 请输入 POP3 服务器的 IP 地址，或由字母、数字、点和连字符组成的名称，例如 pop.example.test。
setup-invalid-imap-host = 请输入 IMAP 服务器的 IP 地址，或由字母、数字、点和连字符组成的名称，例如 imap.example.test。
setup-invalid-smtp-host = 请输入 SMTP 服务器的 IP 地址，或由字母、数字、点和连字符组成的名称，例如 smtp.example.test。
setup-invalid-pop3-port = POP3 端口须为 1 至 65535 之间的数字。
setup-invalid-imap-port = IMAP 端口须为 1 至 65535 之间的数字。
setup-invalid-smtp-port = SMTP 端口须为 1 至 65535 之间的数字。
setup-invalid-username = 请输入用户名。
setup-invalid-password = 请输入密码。

## Account colours: the names of the swatches (their tooltips and names for screen readers)

setup-color-none = 无颜色
setup-color-rose = 玫瑰红
setup-color-clay = 陶土色
setup-color-olive = 橄榄绿
setup-color-sage = 鼠尾草绿
setup-color-teal = 蓝绿色
setup-color-slate = 石板灰
setup-color-iris = 鸢尾蓝
setup-color-mauve = 淡紫色

## Edit Account… (app/src/setup/edit.rs)

# { $account } is the account's name. The heading when there is one account.
setup-edit-account-title = 编辑 { $account }
# The heading when there are several accounts to choose from.
setup-edit-account-title-many = 编辑账户
setup-edit-account-body = Sealwax 会在侧栏中以此名称和颜色显示账户。收件人在邮件中看到的发件人姓名保持不变。
# The caption of the list of accounts to choose from.
setup-edit-account-choice = 账户
# Notifications. { $title } is the account's name; { $error } the reason.
setup-edit-account-saved = 已保存 { $title }
setup-edit-account-save-failed = 无法保存 { $title }：{ $error }

## Remove Account… (app/src/setup/remove.rs)

# { $account } is the account's name. The heading when there is one account.
setup-remove-account-title = 移除 { $account }？
setup-remove-account-title-many = 移除账户？
setup-remove-account-button = 移除
# The name of the list of accounts to choose from, for screen readers.
setup-remove-account-choice = 要移除的账户
setup-remove-account-body = Sealwax 会删除此账户保存在本机的邮件、密钥环中的密码，以及 accounts.toml 中的条目。服务器上的邮件会保留。
setup-remove-account-body-pop3 = Sealwax 会删除此账户保存在本机的邮件、密钥环中的密码，以及 accounts.toml 中的条目。此 POP3 账户的文件夹仅存于本机，已发送的邮件、草稿和服务器上已不存在的邮件将永久删除。
# Notifications. { $address } is the account's email address; { $error } the reason.
setup-remove-account-removed = 已移除 { $address }
setup-remove-account-failed = 无法移除 { $address }：{ $error }
# Why saving or removing an account failed: the { $error } above and in the Edit Account toast.
setup-account-why-keyring = 密钥环拒绝处理凭据
setup-account-why-settings-file = 无法写入 accounts.toml
setup-account-why-store = 本地存储出错
setup-account-why-exists = 已有使用此地址的账户
setup-account-why-missing = 找不到该账户
setup-account-why-sign-in-expired = 登录已过期

## The account assistant: the notification when it is done

# { $address } is the new account's email address.
setup-added = 已添加 { $address }
