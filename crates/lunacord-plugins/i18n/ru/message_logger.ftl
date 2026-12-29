# Settings tab labels (the reference mod settings)
setting-delete-style = Удалённые сообщения (перезапуск)
setting-delete-style-option-off = Выкл.
setting-delete-style-option-overlay = Красный фон
setting-delete-style-option-text = Красный текст
setting-collapse-deleted = Сворачивать удалённые (перезапуск)
setting-edit-history = История правок (перезапуск)
setting-edit-history-option-off = Выкл.
setting-edit-history-option-link = За ссылкой «History»
setting-edit-history-option-below = Под сообщением
setting-edit-history-option-above = Над сообщением (Vencord)
setting-keep-attachments = Сохранять убранные вложения
setting-ignore-bots = Игнорировать ботов
setting-ignore-self = Игнорировать мои сообщения
setting-ignore-users = Игнорируемые пользователи (id)
setting-ignore-channels = Игнорируемые каналы (id)
setting-ignore-guilds = Игнорируемые серверы (id)
setting-keep-across-restarts = Хранить историю между запусками
setting-days-to-keep = Дней хранить историю (0: без лимита)
setting-cache-size = Сколько сообщений помнить до правки или удаления
setting-write-log = Писать messages.jsonl

# Message menu
menu-remove-deleted = Убрать удалённое сообщение
menu-clear-logs = Очистить журнал сообщений
menu-clear-deleted = Очистить удалённые сообщения

# "Clear Message Logs" confirmation
confirm-title = Очистить журнал сообщений?
confirm-body = Забудет все удалённые сообщения и историю правок, что сохранил Message Logger, включая сохранённые на диске
confirm-clear = Очистить
confirm-cancel = Отмена
cleared = Журнал сообщений очищен.
none-to-clear = Удалённых сообщений этого пользователя нет.

# Lines under a message, written into its text where the row cannot draw them
note-deleted = Удалено · { $time }
note-edited = изменено { $time }
note-removed = Убрано { $files } · { $time }
note-empty = (пусто)

# Permanent local archive removal
purge-menu-title = Действия с сообщением
purge-message-id = ID сообщения: { $id }
purge-title = Навсегда удалить локальную копию?
purge-body = Удаляет сохранённое сообщение, историю правок и копии изображений с этого компьютера. Сообщение в Discord и отдельно экспортированные копии не меняются.
purge-code = Для подтверждения введите { $code }. Это локальный код подтверждения, а не код двухфакторной аутентификации Discord.
purge-field = Код подтверждения
purge-confirm = Навсегда удалить локальную копию
purge-wrong = Код не совпал.
purge-expired = Срок подтверждения истёк или аккаунт изменился. Откройте действия с сообщением заново.
purge-failed = Не удалось завершить локальное удаление: { $why }
purge-complete = Локальная копия сообщения и медиа удалена навсегда.
purge-unavailable = Локальное удаление недоступно: { $why }
