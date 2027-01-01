# The /lunacord-phoenix command. Text built inside a `/lunacord-phoenix <name>` subcommand's body runs as this
# plugin, so such texts of other plugins live here, with the plugin id as key prefix.
plugins-header = إضافات Lunacord Phoenix
plugin-off = الإضافة `{ $id }` معطّلة. فعّلها بالأمر `/lunacord-phoenix toggle { $id }`.
unknown-command = أمر غير معروف `{ $name }`.
toggle-unknown = لا توجد إضافة باسم `{ $id }`. جرّب `/lunacord-phoenix plugins`.
toggle-self = لا يمكن للإضافة `{ $id }` أن تعطّل نفسها هنا؛ استخدم `lunacord disable { $id }`.
toggle-on = الإضافة `{ $id }` مفعّلة الآن.
toggle-off = الإضافة `{ $id }` معطّلة الآن.
toggle-reconnect = يسري ذلك عند إعادة اتصال Discord (Ctrl+R).
toggle-failed = تعذر تبديل حالة `{ $id }`: { $error }
owned-no-reply = لم يعمل الأمر `/lunacord-phoenix { $name }`. هل الإضافة مفعّلة؟ فعّلها بالأمر `/lunacord-phoenix toggle { $id }`.
# fake_deafen
fake_deafen-on = تعطيل السماع الوهمي **مفعّل**: يراك الآخرون مكتومًا ومعطّل السماع.
fake_deafen-off = تعطيل السماع الوهمي **متوقف**.
fake_deafen-unknown-state = حالة غير معروفة `{ $state }`. استخدم `on` أو `off`.

# AntiRickroll: `/lunacord-phoenix rickrolls`.
anti_rickroll-none = لم تظهر روابط rickroll بعد.
anti_rickroll-header = الرسائل التي فيها روابط rickroll: { $count }
anti_rickroll-line-known = { $channel } الرسالة { $message }: الرابط `{ $url }` معروف بأنه rickroll.
anti_rickroll-line-custom = { $channel } الرسالة { $message }: يطابق `{ $url }` أحد مرشّحاتك لروابط rickroll.

# rmcord: the command ran without the plugin handling the interaction (shown by the command plugin).
rmcord-no-reply = لم يعمل أمر rmcord. هل الإضافة مفعّلة؟ فعّلها بالأمر `/lunacord-phoenix toggle rmcord`.

# SilentDelete: the command ran without the plugin handling the interaction (shown by the command plugin).
silent_delete-no-reply = لم يعمل أمر SilentDelete. هل الإضافة مفعّلة؟ فعّلها بالأمر `/lunacord-phoenix toggle silent_delete`.
voice_chat_utilities-no-reply = لا شيء لعرضه: استخدم الأمر بصيغة `/lunacord-phoenix vcu`.
# QuestMaster: `/lunacord-phoenix quests`.
quest_master-opening = جارٍ فتح نافذة QuestMaster.
quest_master-starting = جارٍ بدء QuestMaster؛ يُكتب التقدم في سجل Lunacord Phoenix.
quest_master-already = يعمل QuestMaster بالفعل. يعرضه `/lunacord-phoenix quests status`، ويعيد تشغيله `/lunacord-phoenix quests retry`.
quest_master-stopping = جارٍ إيقاف QuestMaster.
quest_master-not-running = لا يعمل QuestMaster.
quest_master-retry = يُعاد تشغيل QuestMaster بعد لحظة؛ ثم اختر المهام بالأمر `/lunacord-phoenix quests start`.
quest_master-claiming = جارٍ استلام مكافأة `{ $id }`؛ تُكتب النتيجة في السجل.
quest_master-claim-none = لا توجد مكافأة لاستلامها في `{ $id }`.
quest_master-claim-missing = حدّد المهمة: `/lunacord-phoenix quests claim <quest id>`.
quest_master-unknown-action = إجراء غير معروف `{ $action }`. استخدم open أو list أو start أو stop أو status أو claim أو retry.
quest_master-list-empty = لم تُحمَّل المهام بعد؛ جارٍ تحميلها الآن. أعد تشغيل الأمر بعد لحظة.
quest_master-list-header = المهام: { $count }
quest_master-list-line = `{ $id }` { $name }: { $type }، { $label }: { $reward }
quest_master-status-header = QuestMaster: { $phase }، الدورة #{ $loop }
quest_master-status-empty = لا توجد مهام بعد.
quest_master-status-line = `{ $id }` { $name }: { $type }، { $state }، { $cur }/{ $max }
quest_master-phase-idle = لا يعمل
quest_master-phase-loading = جارٍ تحميل المهام
quest_master-phase-picker = في انتظار `/lunacord-phoenix quests start`
quest_master-phase-running = يعمل
quest_master-phase-finished = انتهت الدورة
quest_master-st-queue = في قائمة الانتظار
quest_master-st-pending = معلّقة
quest_master-st-running = قيد التنفيذ
quest_master-st-completed = مكتملة
quest_master-st-claimed = استُلمت المكافأة
quest_master-st-failed = أُلغيت
quest_master-st-enroll = يلزم إجراء منك: اقبل المهمة في Discord
quest_master-st-claimable = مكتملة، استلم المكافأة بالأمر `/lunacord-phoenix quests claim { $id }`
quest_master-st-claim-waiting = جارٍ الاستلام...
quest_master-st-claim-failed = يلزم إجراء منك: ابحث في Discord عن اختبار captcha
quest_master-consent-none = لا يوجد تفويض في انتظار الرد.
quest_master-consent-other = التفويض المنتظر يخص التطبيق `{ $id }`.
quest_master-consent-yes = جارٍ تفويض التطبيق `{ $id }` لمهمة الإنجاز.
quest_master-consent-no = لن يُفوَّض التطبيق `{ $id }`.
