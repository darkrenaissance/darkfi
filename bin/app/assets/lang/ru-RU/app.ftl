# Main menu
menu-channels-title = КАНАЛЫ
menu-contacts-title = КОНТАКТЫ
menu-theme = ТЕМА
menu-language = ЯЗЫК
menu-about = о программе
menu-exit-app = выход

# Channel / contact menus
menu-your-public-key = ВАШ ПУБЛИЧНЫЙ КЛЮЧ
menu-add-contact = добавить контакт
menu-add-channel = добавить канал
menu-generate-key = создать ключ
menu-cancel = отмена
menu-done = готово
menu-name-placeholder = ИМЯ
menu-key-placeholder = КЛЮЧ
menu-channel-name-placeholder = #ИМЯ
menu-channel-key-placeholder = КЛЮЧ (НЕОБЯЗАТЕЛЬНО)

# Net status overlay
net-p2p = P2P
net-on = вкл
net-off = выкл
net-transport = Транспорт
net-outbound = ИСХОДЯЩИЕ

# Settings
settings-title = НАСТРОЙКИ
settings-search-placeholder = ПОИСК...

setting-chat-font-size-title = Размер шрифта чата
setting-chat-font-size-desc =
    Размер шрифта чата в пикселях.

# Settings info overlay
setting-chat-is-enabled-title = Включить чат
setting-chat-is-enabled-desc =
    Подключается к сети darkirc и показывает экран чата.

    Когда отключено, экран чата скрыт и плагин не открывает соединений.
setting-net-transport-title = Транспорт
setting-net-transport-desc =
    Как приложение соединяется с узлами darkfi.

    tcp подключается напрямую по TCP с TLS. tor направляет трафик через сеть Tor,
    скрывая ваш IP-адрес от узлов, с которыми вы общаетесь, ценой дополнительной задержки.

    Изменение действует для новых соединений.
setting-wallet-tcp-rpc-title = TCP-адрес darkfid
setting-wallet-tcp-rpc-desc =
    Адрес JSON-RPC узла darkfid, используемый при транспорте tcp.

    Кошелёк синхронизирует баланс и отправляет транзакции через этот узел.
setting-wallet-tor-rpc-title = Tor-адрес darkfid
setting-wallet-tor-rpc-desc =
    Адрес JSON-RPC узла darkfid, используемый при транспорте tor.

    Кошелёк синхронизирует баланс и отправляет транзакции через этот узел.
setting-theme-title = Тема
setting-theme-desc =
    Цветовая схема и оформление всего приложения.

    Смена темы применяется мгновенно.
setting-locale-title = Язык
setting-locale-desc = Язык интерфейса приложения.
setting-win-scale-title = Масштаб окна
setting-win-scale-desc = Масштабирует все элементы интерфейса.
setting-win-sample-count-title = Сглаживание (MSAA)
setting-win-sample-count-desc =
    Количество выборок для мультисэмплового сглаживания (MSAA).

    Более высокие значения дают более гладкие края ценой производительности
    GPU. Значение 1 отключает сглаживание. Вступает в силу после перезапуска
    приложения.
setting-audio-master-volume-title = Общая громкость
setting-audio-master-volume-desc =
    Общая громкость звуков и уведомлений приложения, от 0 (тихо) до 100.

# Wallet
wallet-receive-btn = получить
wallet-send-btn = отправить
wallet-receive-title = ПОЛУЧИТЬ
wallet-send-title = ОТПРАВИТЬ
wallet-tokens-title = ТОКЕНЫ
wallet-chat-btn = ЧАТ
wallet-token-label = Токен
wallet-recipient-label = Получатель
wallet-recipient-address-placeholder = адрес получателя
wallet-tx-fee-label = Комиссия транзакции
wallet-tx-in-process = Транзакция в обработке...
wallet-tx-sending = Отправка
wallet-tx-to = на
wallet-tx-confirmed = Транзакция подтверждена
wallet-tx-failed = Транзакция не удалась
wallet-tx-sent = Отправлено
wallet-tx-failed-to-send = Не удалось отправить
wallet-primary-address = Основной адрес
wallet-pick-token = Выберите токен для отправки
wallet-add-recipient = добавить получателя
wallet-add-amount = добавить сумму
wallet-building-tx = сборка транзакции...
wallet-close = закрыть
wallet-available = Доступно: { $amount }

# Chat command help
chat-nick-desc = Смените ваш ник
chat-me-desc = Отправьте действие

# Chatview file transfer status
chatview-file-status-initializing = запуск fud
chatview-file-status-idle = коснитесь для загрузки
chatview-file-status-downloading = загрузка
chatview-file-status-downloaded = загружено

# Edit action menu
edit-menu-copy = Копировать
edit-menu-paste = Вставить
edit-menu-select-all = Выделить всё
