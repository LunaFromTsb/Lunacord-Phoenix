# Settings tab labels (the reference mod settings)
setting-delete-style = Mensajes eliminados (reinicio)
setting-delete-style-option-off = Desactivado
setting-delete-style-option-overlay = Fondo rojo
setting-delete-style-option-text = Texto rojo
setting-collapse-deleted = Contraer mensajes eliminados (reinicio)
setting-edit-history = Historial de ediciones (reinicio)
setting-edit-history-option-off = Desactivado
setting-edit-history-option-link = Detrás de un enlace "Historial"
setting-edit-history-option-below = Debajo del mensaje
setting-edit-history-option-above = Encima del mensaje (Vencord)
setting-keep-attachments = Conservar archivos adjuntos eliminados
setting-ignore-bots = Ignorar bots
setting-ignore-self = Ignorar mis mensajes
setting-ignore-users = Usuarios ignorados (ids)
setting-ignore-channels = Canales ignorados (ids)
setting-ignore-guilds = Servidores ignorados (ids)
setting-keep-across-restarts = Conservar el historial entre reinicios
setting-days-to-keep = Días que conservar el historial (0: sin límite)
setting-cache-size = Mensajes recordados antes de una edición o eliminación
setting-write-log = Escribir messages.jsonl

# Message menu
menu-remove-deleted = Quitar mensaje eliminado
menu-clear-logs = Borrar registros de mensajes
menu-clear-deleted = Borrar mensajes eliminados

# "Clear Message Logs" confirmation
confirm-title = ¿Borrar registros de mensajes?
confirm-body = Olvida todos los mensajes eliminados y el historial de ediciones que guardó Message Logger, incluidos los ya guardados
confirm-clear = Borrar
confirm-cancel = Cancelar
cleared = Registros de mensajes borrados.
none-to-clear = No hay mensajes eliminados de este usuario que borrar.

# Lines under a message, written into its text where the row cannot draw them
note-deleted = Eliminado · { $time }
note-edited = editado { $time }
note-removed = Eliminado { $files } · { $time }
note-empty = (vacío)

# Permanent local archive removal
purge-menu-title = Acciones del mensaje
purge-message-id = ID del mensaje: { $id }
purge-title = ¿Eliminar la copia local permanentemente?
purge-body = Elimina este mensaje guardado, su historial de cambios y las imágenes en caché de este equipo. Discord y las copias exportadas por separado no cambian.
purge-code = Escribe { $code } para confirmar. Es un código de confirmación local, no de 2FA de Discord.
purge-field = Código de confirmación
purge-confirm = Eliminar la copia local permanentemente
purge-wrong = El código no coincide.
purge-expired = La confirmación caducó o la cuenta cambió. Abre de nuevo las acciones del mensaje.
purge-failed = No se pudo completar la eliminación local: { $why }
purge-complete = El mensaje y los archivos guardados localmente se eliminaron permanentemente.
purge-unavailable = La eliminación local no está disponible: { $why }
