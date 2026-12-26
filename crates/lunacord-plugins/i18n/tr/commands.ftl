# The /lunacord-phoenix command. Text built inside a `/lunacord-phoenix <name>` subcommand's body runs as this
# plugin, so such texts of other plugins live here, with the plugin id as key prefix.
plugins-header = Lunacord Phoenix eklentileri
plugin-off = `{ $id }` eklentisi kapalı. Açmak için `/lunacord-phoenix toggle { $id }` kullan.
unknown-command = Bilinmeyen komut `{ $name }`.
toggle-unknown = `{ $id }` adlı bir eklenti yok. `/lunacord-phoenix plugins` komutunu dene.
toggle-self = `{ $id }` kendini buradan kapatamaz; `lunacord disable { $id }` kullan.
toggle-on = `{ $id }` artık açık.
toggle-off = `{ $id }` artık kapalı.
toggle-reconnect = Discord yeniden bağlandığında geçerli olur (Ctrl+R).
toggle-failed = `{ $id }` açılamadı veya kapatılamadı: { $error }
owned-no-reply = `/lunacord-phoenix { $name }` komutu çalışmadı. Eklenti açık mı? Açmak için `/lunacord-phoenix toggle { $id }` kullan.
# fake_deafen
fake_deafen-on = Sahte sağırlaştırma **açık**: başkaları seni susturulmuş ve sağırlaştırılmış görür.
fake_deafen-off = Sahte sağırlaştırma **kapalı**.
fake_deafen-unknown-state = Bilinmeyen durum `{ $state }`. `on` veya `off` kullan.

# AntiRickroll: `/lunacord-phoenix rickrolls`.
anti_rickroll-none = Henüz rickroll bağlantısı görülmedi.
anti_rickroll-header = Rickroll bağlantısı içeren mesajlar: { $count }
anti_rickroll-line-known = { $channel } kanalı, { $message } mesajı: `{ $url }` bilinen bir rickroll.
anti_rickroll-line-custom = { $channel } kanalı, { $message } mesajı: `{ $url }` rickroll filtrelerinden biriyle eşleşiyor.

# rmcord: the command ran without the plugin handling the interaction (shown by the command plugin).
rmcord-no-reply = rmcord komutu çalışmadı. Eklenti açık mı? Açmak için `/lunacord-phoenix toggle rmcord` kullan.

# SilentDelete: the command ran without the plugin handling the interaction (shown by the command plugin).
silent_delete-no-reply = SilentDelete komutu çalışmadı. Eklenti açık mı? Açmak için `/lunacord-phoenix toggle silent_delete` kullan.
voice_chat_utilities-no-reply = Gösterilecek bir şey yok: `/lunacord-phoenix vcu` olarak çalıştır.
# QuestMaster: `/lunacord-phoenix quests`.
quest_master-opening = QuestMaster penceresi açılıyor.
quest_master-starting = QuestMaster başlatılıyor; ilerleme Lunacord Phoenix günlüğüne yazılır.
quest_master-already = QuestMaster zaten çalışıyor. `/lunacord-phoenix quests status` durumunu gösterir; `/lunacord-phoenix quests retry` yeniden başlatır.
quest_master-stopping = QuestMaster durduruluyor.
quest_master-not-running = QuestMaster çalışmıyor.
quest_master-retry = QuestMaster birazdan yeniden başlar; sonra `/lunacord-phoenix quests start` ile görevleri seç.
quest_master-claiming = `{ $id }` görevinin ödülü alınıyor; sonuç günlüğe yazılır.
quest_master-claim-none = `{ $id }` görevinin alınacak ödülü yok.
quest_master-claim-missing = Görevi belirt: `/lunacord-phoenix quests claim <quest id>`.
quest_master-unknown-action = Bilinmeyen işlem `{ $action }`. Şunlardan birini kullan: open, list, start, stop, status, claim, retry.
quest_master-list-empty = Henüz görev yüklenmedi; şimdi yükleniyor. Komutu birazdan yeniden çalıştır.
quest_master-list-header = Görevler: { $count }
quest_master-list-line = `{ $id }` { $name }: { $type }, { $label }: { $reward }
quest_master-status-header = QuestMaster: { $phase }, döngü #{ $loop }
quest_master-status-empty = Henüz iş yok.
quest_master-status-line = `{ $id }` { $name }: { $type }, { $state }, { $cur }/{ $max }
quest_master-phase-idle = çalışmıyor
quest_master-phase-loading = görevler yükleniyor
quest_master-phase-picker = `/lunacord-phoenix quests start` bekleniyor
quest_master-phase-running = çalışıyor
quest_master-phase-finished = döngü bitti
quest_master-st-queue = sırada
quest_master-st-pending = beklemede
quest_master-st-running = çalışıyor
quest_master-st-completed = tamamlandı
quest_master-st-claimed = ödül alındı
quest_master-st-failed = yarıda kesildi
quest_master-st-enroll = işlem gerekli: görevi Discord'da kabul et
quest_master-st-claimable = tamamlandı, ödülü `/lunacord-phoenix quests claim { $id }` ile al
quest_master-st-claim-waiting = ödül alınıyor...
quest_master-st-claim-failed = işlem gerekli: Discord'da captcha olup olmadığına bak
quest_master-consent-none = Yanıt bekleyen bir yetkilendirme yok.
quest_master-consent-other = Bekleyen yetkilendirme `{ $id }` uygulaması için.
quest_master-consent-yes = Başarım görevi için `{ $id }` uygulaması yetkilendiriliyor.
quest_master-consent-no = `{ $id }` uygulaması yetkilendirilmiyor.
