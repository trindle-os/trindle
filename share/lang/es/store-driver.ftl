store-driver-head = { $name } contiene un controlador o un servicio en segundo plano, así que no puede funcionar en un sandbox.
store-driver-install = Instalar
store-driver-ask = ¿Instalar { $name } para todo el equipo?
store-driver-warning-driver = Contiene un controlador, así que no puede funcionar en un sandbox. Pasa a formar parte del sistema y puede leer, cambiar y borrar todo lo que hay en este equipo. Un controlador defectuoso puede impedir que el equipo arranque.
store-driver-warning-service = Contiene un servicio en segundo plano, así que no puede funcionar en un sandbox. Pasa a formar parte del sistema y puede leer, cambiar y borrar todo lo que hay en este equipo.
store-driver-warning-both = Contiene un controlador y un servicio en segundo plano, así que no puede funcionar en un sandbox. Pasa a formar parte del sistema y puede leer, cambiar y borrar todo lo que hay en este equipo. Un controlador defectuoso puede impedir que el equipo arranque.
store-driver-row-file = Archivo
store-driver-row-holds = Contiene
store-driver-row-also = También instala
store-driver-row-removes = Quita
store-driver-row-snapshot = Instantánea
store-driver-row-updates = Actualizaciones
store-driver-updates-none = Ninguna
store-driver-updates-source = De su propia fuente
store-driver-also =
    { $count ->
        [0] Nada
        [one] { $count } paquete de Debian
       *[other] { $count } paquetes de Debian
    }
store-driver-nothing = Nada
store-driver-snapshot-made = Se crea antes
store-driver-snapshot-none = No disponible
store-driver-holds-driver = Controlador
store-driver-holds-service = Servicio en segundo plano
store-driver-holds-startup = Scripts de arranque
store-driver-holds-kernel = Parte del núcleo
store-driver-holds-source = Fuente de software
store-driver-holds-key = Clave de firma
store-driver-holds-setuid = Programa con permisos de administrador: { $file }
store-driver-holds-sudo = Regla de sudo: { $file }
store-driver-holds-polkit = Regla de permisos: { $file }
store-driver-holds-cron = Tarea programada: { $file }
store-driver-holds-more = { $count } más
store-driver-cancel = Cancelar
store-driver-go = Instalar
store-driver-reading = Leyendo el paquete…
store-driver-installing = Instalando
store-driver-installed = { $name } está instalado para todo el equipo.
store-driver-restart = Reinicia para terminar.
store-driver-secure-key = Con Secure Boot activado, este controlador no se cargará hasta que se apruebe la clave de controladores de este equipo.
store-driver-secure-module = Con Secure Boot activado, puede que este controlador no se cargue.
store-driver-no-snapshot = No se pudo crear la instantánea. ¿Instalar sin ella?
store-driver-changed = La instalación ha cambiado. Revísala de nuevo.
store-driver-row-driver = Controlador, para todo el equipo
store-driver-row-service = Servicio, para todo el equipo
store-driver-row-both = Controlador y servicio, para todo el equipo
store-driver-row-half = Sin terminar
store-driver-uninstall = Desinstalar
store-driver-stays = Se queda: { $what }
store-driver-stays-headers = Cabeceras de Linux
store-driver-removed = Eliminado: { $what }
store-driver-un-ask = ¿Desinstalar { $name }?
store-driver-un-driver =
    { $count ->
        [0] Se quita el controlador. Después, hay que reiniciar el equipo.
        [one] Se quitan el controlador y { $count } paquete instalado con él. Después, hay que reiniciar el equipo.
       *[other] Se quitan el controlador y { $count } paquetes instalados con él. Después, hay que reiniciar el equipo.
    }
store-driver-un-both =
    { $count ->
        [0] Se quitan el controlador y su servicio en segundo plano. Después, hay que reiniciar el equipo.
        [one] Se quitan el controlador, su servicio en segundo plano y { $count } paquete instalado con él. Después, hay que reiniciar el equipo.
       *[other] Se quitan el controlador, su servicio en segundo plano y { $count } paquetes instalados con él. Después, hay que reiniciar el equipo.
    }
store-driver-un-service =
    { $count ->
        [0] Se quita el servicio en segundo plano.
        [one] Se quitan el servicio en segundo plano y { $count } paquete instalado con él.
       *[other] Se quitan el servicio en segundo plano y { $count } paquetes instalados con él.
    }
store-driver-not-offered = El archivo no contiene ningún controlador ni servicio en segundo plano.
store-driver-unreadable = No se pudo leer el paquete.
store-driver-bad-path = El paquete contiene una ruta de archivo que lleva fuera de su sitio.
store-driver-arch = El paquete es para equipos { $arch }.
store-driver-trindle = El paquete forma parte de Trindle.
store-driver-essential = El paquete se declara esencial.
store-driver-debian-name = Debian tiene un paquete llamado { $name }.
store-driver-no-lists = Falta la lista de paquetes de Debian. Busca actualizaciones primero.
store-driver-removes-needed = Quitaría { $name }, que el equipo necesita.
store-driver-changes-needed = Necesita una versión más nueva de { $name }. Actualiza el equipo primero.
store-driver-replaces = Ocupa el lugar de { $name }.
store-driver-downgrade = Instalaría versiones más antiguas de paquetes.
store-driver-elsewhere = Necesita { $name }, que no es de Debian.
store-driver-overwrites = Sobrescribiría { $file }.
store-driver-diverts = Aparta archivos de otro paquete.
store-driver-apt = No se puede instalar: { $why }
store-driver-not-regular = No se pudo entregar el archivo.
store-driver-too-big = El paquete es demasiado grande.
store-driver-not-same = El archivo no es el que se mostró.
store-driver-snapshot-failed = No se pudo crear la instantánea.
store-driver-failed = { $name } no se instaló y se ha vuelto a quitar.
store-driver-build = No se pudo compilar el controlador para este equipo, así que se ha vuelto a quitar.
store-driver-stuck = { $name } solo está instalado en parte. Desinstálalo desde Instaladas.
store-driver-diverted = { $name } apartó archivos del sistema, así que se ha vuelto a quitar.
store-driver-not-listed = Eso no se instaló desde un archivo.
store-driver-other-version = La versión instalada ha cambiado, así que no se quitó.
store-driver-takes-more = Al quitarlo también se quitaría { $name }.
store-driver-left = Sus propios pasos de desinstalación fallaron y se omitieron. Puede que queden algunos de sus archivos.
polkit-step-driver-take = Leer un paquete de controlador
polkit-step-driver-install = Instalar { $name } para todo el equipo desde { $file } ({ $code })
polkit-step-driver-remove = Desinstalar { $name } de todo el equipo
store-driver-snapshot-name = Antes de instalar { $name }
