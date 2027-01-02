# Registro de cambios (Español)

<p align="center">
  <a href="../../../CHANGELOG.md">English</a> · <b>Español</b> · <a href="CHANGELOG.zh.md">简体中文</a> ·
  <a href="CHANGELOG.ru.md">Русский</a> · <a href="CHANGELOG.uk.md">Українська</a> · <a href="CHANGELOG.fa.md">فارسی</a> ·
  <a href="CHANGELOG.ar.md">العربية</a> · <a href="CHANGELOG.tr.md">Türkçe</a> · <a href="CHANGELOG.vi.md">Tiếng Việt</a>
</p>

> Traducción automática del registro de cambios en inglés. Si algo no está claro, la versión en inglés es la referencia. Las correcciones son bienvenidas en un issue de GitHub.

Cada versión explica qué cambió y por qué te importa. Las copias instaladas se actualizan solas (Ajustes → Instalar actualizaciones de Reality Hop automáticamente). Para actualizar a mano, descarga `RealityHop.exe` (Windows) o el `.dmg` de tu Mac desde la versión publicada.

## 2.2.4 (2027-01-01)

**Por qué actualizar:** el router vuelve a recibir sing-box 1.14.13 y posteriores.

- Corregido: el núcleo del router no se compilaba con sing-box 1.14.13, que cambió una línea que la compilación modifica. Los routers se quedaban en 1.14.12.
- Actualizado: serde_json 1.0.158 y los demás crates de Cargo.lock.

## 2.2.3 (2026-12-27)

**Por qué actualizar:** los dispositivos detrás del router ya no filtran DNS, IPv6 ni otro tráfico fuera del túnel, las llamadas y los juegos por UDP funcionan allí, y los nodos muy lentos se reemplazan.

- Seguridad: el DNS de los dispositivos que el router lleva por el túnel también va por el túnel, al servidor de nombres de Ajustes. Antes tu proveedor podía leerlo. Los nombres de tu propia red (`.lan`) los sigue dando el router.
- Seguridad: cuando eliges dispositivos sueltos, su IPv6 se rechaza y usan el IPv4 del túnel. Antes salía fuera del túnel.
- Seguridad: mientras sing-box está caído en el router, los dispositivos del túnel se quedan sin internet en lugar de salir fuera del túnel. Una recarga del cortafuegos ya no deja pasar tráfico.
- Seguridad: las actualizaciones de sing-box para el túnel del PC necesitan una attestation de compilación de GitHub del propio workflow de sing-box. Si falta o es incorrecta, se rechaza.
- Seguridad: los archivos de configuración del router, que contienen claves de nodos, solo los puede leer root.
- Corregido: después de que un dispositivo del túnel usara un servidor UDP (una llamada, un juego, WireGuard), el router descartaba el UDP posterior a ese servidor de todos los dispositivos.
- Corregido: la prueba de velocidad se saltaba los nodos más lentos (menos de unos 5 Mbps) y seguían en uso. Ahora se reemplazan.
- Cambiado: pulsa «Enviar al router» una vez después de esta actualización para que el router reciba sus correcciones.
- Actualizado: Rust 1.101.0, ureq 3.6.1, action-gh-release 3.1.1 y otros crates en Cargo.lock.

## 2.2.2 (2026-12-22)

**Por qué actualizar:** las actualizaciones solo se instalan cuando la firma de GitHub demuestra que las creó este repositorio, puedes usar varios routers y el registro de cambios está en los 9 idiomas.

- Nuevo: varios routers. Cada uno tiene su propia clave SSH, nombre, lista de dispositivos y configuración. Reality Hop encuentra el router de la red en la que estás por su dirección de hardware y por la clave que lo abre, y cambia solo. Añade uno en Ajustes → Tus routers.
- Seguridad: cada actualización y cada versión para el router necesita ahora una attestation de compilación de GitHub hecha por el workflow de este repositorio para esa versión exacta. Si falta o es incorrecta, se rechaza. Las copias hasta la 2.2.1 se actualizan una vez más con la comprobación anterior.
- Seguridad: tu propio archivo de clave del router debe ser Ed25519, ECDSA o RSA de al menos 3072 bits. La clave que crea Reality Hop ya era Ed25519.
- Seguridad: el paso de administrador del instalador ya no sigue enlaces a otras carpetas, carga solo los módulos de PowerShell propios de Windows y obtiene el usuario y la carpeta de Windows del propio Windows.
- Corregido: cuando fallaba una copia durante una instalación o actualización (disco lleno, antivirus), podía faltar el programa o sing-box. Ahora vuelve el anterior.
- Corregido: la configuración ya no se instala en una carpeta con otros archivos. Una desinstalación también los habría borrado.
- Corregido: «Añadir clave al router» vuelve a usar la clave que crea Reality Hop después de haber usado tu propio archivo de clave.
- Cambiado: el registro de cambios está traducido a los 9 idiomas. Las notas de cada versión empiezan con enlaces a ellos.
- Cambiado: se rechazan las listas de nodos y las respuestas de API de más de 64 MB.
- Actualizado: action-gh-release 3.1.0, fancy-regex 0.22.0, libc 0.2.192 y otros crates en Cargo.lock.

## 2.2.1 (2026-12-13)

**Por qué actualizar:** la ventana ya no muestra todos los nodos como muertos, ni el túnel del PC como caído, cuando PIA acaba de reconectarse.

- Corregido: alrededor de una reconexión de PIA, las conexiones a la API de control del túnel del PC pueden atascarse unos segundos. Una sola respuesta perdida marcaba los 6 nodos como "Muerto · api caída" hasta la siguiente comprobación. Ahora se pregunta a la API hasta 3 veces, y los nodos que no se pudieron probar aparecen como "sin probar en el túnel", no como muertos.
- Corregido: tras reiniciar el túnel, la ventana podía comprobar demasiado pronto y mostrar "Caído" y "Esperando reinicio del PC". Ahora espera a que PIA esté estable y el túnel responda.
- Cambiado: correcciones de puntuación y redacción en el README, en los 9 idiomas.
- Actualizado: tauri 2.13.1, tauri-build 2.8.1, action-gh-release 3.0.6 y los demás crates de Cargo.lock.

## 2.2.0 (2026-12-09)

**Por qué actualizar:** puedes añadir tus propios servidores VLESS + REALITY, el vigilante gestiona los cortes de PIA sin descartar nodos buenos y los escaneos de nodos terminan antes.

- Nuevo: Ajustes tiene una tarjeta "Tus propios servidores". Pega enlaces `vless://` o rellena los campos. Tus servidores van al túnel del PC y al router, siempre se usan primero y nunca se sustituyen. Hasta 5, para que quede una ranura con un nodo público de reserva. Solo se acepta VLESS + REALITY con el flujo vision en el puerto 443 de una dirección IPv4 pública.
- Nuevo: un nodo que falla en el registro del túnel del PC en 2 caídas de PIA el mismo día se sustituye.
- Corregido: durante un corte, una ronda de pruebas en la que no pasa ningún nodo ya no cuenta contra los nodos, así que la bóveda no se vacía. Un nodo probado por separado sí cuenta.
- Corregido: mientras PIA sigue caída, las comprobaciones de rescate empiezan cada 5 minutos y se espacian hasta cada 30 minutos, en vez de cada 5 minutos durante horas.
- Corregido: la prueba de velocidad espera 5 minutos tras arrancar el vigilante. Las horas de la última prueba de velocidad y de la última renovación de la bóveda sobreviven a un reinicio, así que un reinicio no las adelanta.
- Corregido: las líneas del registro nombran la lista que no se pudo descargar y dicen "ningún nodo descargó nada" cuando todos miden 0 Mbps. La línea de velocidad vacía ha desaparecido.
- Cambiado: los escaneos hacen hasta 64 pruebas de handshake a la vez con un límite de 8 s, y 256 comprobaciones de puerto a la vez, así que tardan menos.
- Actualizado: serde 1.0.230 (la 1.0.229 fue retirada) y los demás crates de Cargo.lock.

## 2.1.9 (2026-12-06)

**Por qué actualizar:** desactivar el vigilante en segundo plano ahora sí impide que arranque al iniciar sesión, y activarlo ya no dice que el Programador de tareas lo rechazó.

- Corregido: una tarea de inicio de sesión creada por un paso de administrador no se podía sobrescribir, así que al activar el vigilante se recurría a la carpeta Inicio y se decía que el Programador de tareas lo rechazó. Una tarea que ya ejecuta el vigilante para ti ahora cuenta como instalada.
- Corregido: desactivar el vigilante dejaba esa tarea en su sitio, así que seguía arrancando al iniciar sesión. Ahora siempre se elimina, con un aviso UAC cuando solo un administrador puede quitarla.
- Actualizado: serde_json 1.0.157, fancy-regex 0.21.0, ureq 3.6.0, cargo-deny 0.22.3 y los demás crates de Cargo.lock.

## 2.1.8 (2026-12-01)

**Por qué actualizar:** la ventana ya no dice que los nodos que funcionan necesitan un reinicio mientras un nuevo conjunto de nodos espera a que PIA se desconecte.

- Corregido: mientras PIA está conectada, un nuevo conjunto de nodos espera al siguiente reinicio del túnel del PC para que PIA no se caiga. La ventana mostraba entonces los nodos en espera y pedía un reinicio, aunque los nodos en uso funcionaban. Ahora muestra y prueba los nodos que usa el túnel del PC y dice que el nuevo conjunto espera.
- Actualizado: windows-sys 0.101.0 y los demás crates de Cargo.lock.

## 2.1.7 (2026-11-30)

**Por qué actualizar:** sing-box en este PC y en el router se revisa con cada búsqueda de actualizaciones, los comandos del router son más seguros y la compilación ya no usa un crate retirado.

- Cambiado: Buscar actualizaciones también revisa sing-box en este PC y en el router, y muestra una línea para cada uno. Un sing-box más nuevo para este PC se instala al momento; para el router se pregunta antes.
- Cambiado: la comprobación en segundo plano busca un sing-box nuevo cada 6 horas, no una vez al día. Con la ventana cerrada, una nueva compilación para el router se anuncia una vez.
- Cambiado: Más tarde en la oferta de actualización del router la oculta 4 horas, no 3 días.
- Corregido: dos actualizaciones de sing-box podían ejecutarse a la vez y pisarse. Ahora se ejecuta una cada vez.
- Seguridad: los comandos del router pasan el secreto de la API, las etiquetas y las direcciones de los nodos como valores entrecomillados. Al shell del router solo llega una dirección IPv4 pública simple.
- Seguridad: sha2 0.11.2 fue retirado de crates.io. Reality Hop usa ahora 0.11.3.
- Cambiado: la tarjeta de la estrella en la página de configuración es igual a la de la ventana de actualización.
- Cambiado: Tauri 2.13.0, action-gh-release 3.0.5 y crates actualizados.

## 2.1.6 (2026-11-27)

**Por qué actualizar:** la oferta de actualización del router ya no se pierde detrás de Ajustes, Ajustes nombra bien las actualizaciones y las búsquedas de actualizaciones ya no fallan tras unos cuantos reinicios.

- Corregido: Ajustes llamaba versión anterior a una compilación alfa o beta más nueva, como de 1.15.0-alpha.13 a 1.15.0-alpha.15.
- Corregido: cerrar Ajustes mientras la oferta de actualización del router esperaba detrás contaba como Más tarde y la ocultaba 3 días. Ahora la oferta vuelve a aparecer al cerrar Ajustes.
- Corregido: unos cuantos reinicios en una hora agotaban el límite de peticiones de GitHub y las búsquedas de actualizaciones fallaban con HTTP 403. Las respuestas de GitHub se guardan 15 minutos, y se usa la última cuando GitHub se niega.
- Cambiado: el flujo de compilación del router hace los commits como propietario del repositorio, no como github-actions[bot].

## 2.1.5 (2026-11-27)

**Por qué actualizar:** Comprobar ahora y los reinicios del túnel ya no muestran como muertos nodos que funcionan mientras PIA se reconecta.

- Corregido: Comprobar ahora y la comprobación tras un reinicio del túnel probaban los nodos mientras PIA se reconectaba y mostraban como muertos nodos que funcionaban. Ahora esperan a PIA, hasta 45 s, y vuelven a probar un nodo fallido 10 s después antes de marcarlo como muerto.
- Cambiado: las compilaciones de sing-box para el router se revisan cada 6 horas y se publican solas tras las pruebas en Linux, sin pull request que fusionar. Reality Hop sigue preguntando antes de actualizar el router.

## 2.1.4 (2026-11-27)

**Por qué actualizar:** el túnel del PC ya no conserva nodos muertos mientras PIA está conectada, los dispositivos del router ya no reciben nodos que solo fallan desde el router, y el router vuelve a arrancar su túnel tras un fallo.

- Corregido: mientras PIA estaba conectada, el túnel del PC conservaba su antiguo conjunto de nodos hasta que PIA mostraba "Disconnected", lo que casi nunca ocurre. Ahora toma el conjunto en espera cuando PIA se cae, o cuando funciona menos de la mitad de sus nodos en uso.
- Corregido: los nodos que solo fallaban desde el router nunca se sustituían. La comprobación de cada hora ahora también prueba el túnel del router y sustituye los nodos que fallan allí dos veces, con 30 s de diferencia.
- Corregido: si sing-box en el router fallaba o no volvía tras un reinicio, los dispositivos del router se quedaban sin internet. La autorreparación del router ahora lo arranca de nuevo en 2 minutos. Un servicio apagado a propósito no se toca.
- Cambiado: Rust 1.100.1, cargo-deny 0.22.2 y crates actualizados.

## 2.1.3 (2026-11-25)

**Por qué actualizar:** más nodos para elegir, pruebas de velocidad que ya no suspenden a nodos buenos, y Candidatos muestra cada prueba mientras se ejecuta.

- Corregido: las pruebas de velocidad y de conexión duradera suspendían a nodos buenos cuando CacheFly enviaba una página de relleno. En ese caso cambian a Cloudflare.
- Corregido: un nodo conservado que fallaba su prueba tras un cambio podía marcarse como que funciona. Ahora se sustituye o se marca como fallido.
- Corregido: los fallos de prueba durante una caída de PIA contaban contra el nodo. Ya no se cuentan.
- Corregido: los botones Arreglar descartaban el nodo seleccionado cuando ningún repuesto daba mejor resultado. Ahora lo conservan.
- Cambiado: la lista de nodos también viene de [morpheusadam/v2ray-config](https://github.com/morpheusadam/v2ray-config), que se lee primero, junto a FastNodes. La aplicación, la documentación y LICENSE lo nombran.
- Cambiado: los nodos lentos, incluidos los de 0 Mbps, tienen una prueba de velocidad propia.
- Cambiado: Candidatos muestra cada prueba mientras se ejecuta y ordena las filas según llegan los pings y los resultados. Tiene un botón Probar todos. Una fila muestra vacío el ping 443 mientras se mide, y ningún "?" mientras se busca la causa de un fallo. El registro cuenta las causas de los fallos.
- Cambiado: la barra de actividad se llena de izquierda a derecha según lo que tardó la acción la última vez, y también se ve encima de cada diálogo abierto.

## 2.1.2 (2026-11-25)

**Por qué actualizar:** la lista de nodos se descarga de nuevo, el túnel del Mac aguanta los cambios de PIA y los escaneos encuentran antes nodos que funcionan de verdad.

- Corregido: la lista de nodos devolvía 404 porque su fuente la movió a otra rama. Reality Hop lee la nueva dirección.
- Corregido: en macOS el túnel del PC cerraba todas las conexiones cada vez que PIA cambiaba las rutas.
- Corregido: en un Mac detrás de PIA el ping 443 respondía en 1 ms más o menos y no significaba nada. Ahora mide la respuesta del servidor a un hello TLS.
- Corregido: un escaneo durante un fallo de red dejaba nodos buenos fuera de las pruebas siguientes. Los fallos que pueden pasar más tarde caducan en 1 hora. Los nodos con un certificado erróneo siguen fuera.
- Corregido: una ráfaga de caídas de PIA iniciaba una búsqueda de culpable y una prueba de nodos por cada caída. Ahora se ejecuta una de cada por ráfaga, y no hay cambios de nodo ni pruebas de velocidad hasta que PIA esté estable.
- Corregido: un nodo fijado se perdía cuando PIA se reconectaba.
- Corregido: las direcciones de prueba que dejaba Reality Hop se quedaban en la lista de exclusión de PIA.
- Corregido: la ventana tenía una esquina blanca en la barra de desplazamiento.
- Cambiado: los nodos que funcionan se cuentan sobre las 6 ranuras ("5 / 6", no "5 / 5"). Una ranura vacía sale en rojo en el anillo de la bandeja.
- Cambiado: los nodos se vuelven a probar cada minuto, con una prueba de conexión duradera y otra de velocidad mínima. La dirección del tráfico sigue al servidor de PIA que se usa de verdad. El registro tiene una línea por conexión.
- Cambiado: pruebas de nodos más rápidas, los nodos más rápidos primero y una prueba de velocidad más justa. Los escaneos pasan del primer lote y reponen hasta 6 nodos.
- Cambiado: arrastra PC o Router sobre un nodo para fijarlo. La ventana muestra un nodo fijado como el que está en uso. Candidatos tiene Probar 50 más y una etiqueta 200ms+.
- Cambiado: en Francia, Reality Hop resuelve nombres con Cloudflare (1.1.1.2), ya que Quad9 deja de dar servicio en Francia.
- Cambiado: los iconos de la barra lateral en Mac son como los de Windows. La documentación añade capturas de la instalación en Mac y los ajustes de DNS de PIA.

## 2.1.1 (2026-11-24)

**Por qué actualizar:** PIA vuelve antes tras una caída, los nodos lentos se detectan en menos de una hora, y la ventana muestra más y coincide con la bandeja.

- Corregido: tras una caída de PIA el túnel conservaba el mismo nodo hasta 10 minutos aunque ya no pasara tráfico. Ahora todos los nodos se prueban en cuanto hay una caída, y un nodo que rompió PIA pero aún pasa la prueba rápida se aparta 10 minutos.
- Corregido: un nodo que se volvía lento después de elegirlo solo lo detectaba la prueba de velocidad de cada 6 horas. Ahora la prueba de velocidad va con cada comprobación periódica (Ajustes: cada 1 a 24 horas), y sigue esperando mientras juegas o descargas.
- Corregido: la bandeja mostraba un nodo lento en naranja y la ventana en verde. La ventana ahora lo marca "Funciona, pero lento", y el icono de la ventana y el punto de la barra lateral siguen a la bandeja.
- Corregido: los nombres de las empresas de alojamiento se cortaban a 22 caracteres. Ahora se guardan hasta 60 y los cortados se buscan de nuevo.
- Corregido: las escrituras sin terminar (.tmp) y otros archivos sobrantes se quedaban en la carpeta de instalación. Se eliminan al arrancar, y rh-test.exe se elimina tras cada prueba de nodos.
- Corregido: el texto emergente de la bandeja podía perder el final a partir de los 127 caracteres que muestra Windows.
- Cambiado: las tablas de nodos y Candidatos muestran la empresa de alojamiento (PROVEEDOR) y ajustan las columnas a su contenido, dejando sitio para ESTADO.
- Cambiado: el gráfico Últimas 24 horas tiene un botón Borrar, una entrada de leyenda para PIA de vuelta, los totales de tiempo sin PIA y textos emergentes en cada evento. Los informes de problemas añaden el tiempo sin PIA.
- Cambiado: el texto emergente de la bandeja muestra la versión.

## 2.1.0 (2026-11-23)

**Por qué actualizar:** muchas menos caídas de PIA, sobre todo con dos PC en un router, y sin prueba de velocidad mientras juegas.

- Corregido: cuando otro PC cambiaba los nodos del router, este PC reiniciaba su túnel al momento y PIA se caía. Ahora conserva sus nodos que funcionan mientras PIA está conectada, y toma el nuevo conjunto cuando PIA no está conectada o en su próximo reinicio.
- Corregido: un nodo que rompe las conexiones largas pasaba todas las comprobaciones y tiraba PIA cada pocos minutos. Un nodo en uso en 3 caídas de PIA en una hora ahora se sustituye al momento y queda fuera 12 horas.
- Corregido: Iniciar después de Detener, o volver a activar el vigilante en Ajustes, no reiniciaba el vigilante hasta volver a abrir Reality Hop.
- Corregido: el seguimiento del estado de PIA seguía en marcha después de parar el vigilante.
- Corregido: la ventana y el vigilante podían cambiar los nodos y el túnel a la vez, y el botón Cancelar de la ventana podía parar el trabajo del vigilante. Ahora se turnan, y Cancelar solo para la acción de la ventana.
- Cambiado: la prueba de velocidad de cada 6 horas espera mientras pasa tráfico por el túnel (un juego, una llamada, una descarga), hasta un día. Cambiar un nodo lento que aún funciona ya no reinicia el túnel mientras PIA está conectada.
- Cambiado: los nodos tomados del router ya no pasan una prueba de descarga al momento.
- Cambiado: los informes de problemas anónimos añaden el estado del túnel del PC y de PIA, los pings de cada nodo en 48 horas y un historial de actividad de 48 horas. Todo lo personal se sigue quitando.
- Cambiado: rh-test.exe es un enlace físico a rh-core.exe en lugar de una segunda copia de 79 MB, y esperar a un programa usa menos CPU en Windows.

## 2.0.7 (2026-11-21)

**Por qué actualizar:** Buscar actualizaciones en Ajustes ahora muestra la ventana de actualización cuando hay una.

- Corregido: Buscar actualizaciones en Ajustes encontraba la actualización pero no la mostraba. Ahora Ajustes se cierra y se abre la ventana de actualización.

## 2.0.6 (2026-11-21)

**Por qué actualizar:** la leyenda de Últimas 24 horas ya no muestra cada etiqueta dos veces.

- Corregido: la leyenda de Últimas 24 horas podía mostrar dos veces PIA caída, Nodo sustituido, Reinicio del túnel y Rescate cuando el gráfico se dibujaba dos veces seguidas al abrir la ventana.
- Cambiado: jiff 1.0.2.

## 2.0.5 (2026-11-20)

**Por qué actualizar:** Detener y Reiniciar ahora cierran de verdad el túnel del PC, y los botones de carpetas y de GitHub vuelven a funcionar.

- Corregido: Detener dejaba el túnel del PC en marcha cuando Windows no permitía a Reality Hop cerrarlo, así que la aplicación VPN aún podía conectarse. Detener ahora lo cierra en el mismo paso UAC.
- Corregido: Reiniciar fallaba con "an old rh-core would not stop" y el túnel conservaba los nodos antiguos. Reality Hop ahora pide UAC una vez para cerrarlo y luego lo arranca con los nodos nuevos.
- Corregido: Abrir carpeta del backend, Abrir carpeta de registros, Dar una estrella en GitHub y Todos los cambios en GitHub no hacían nada en Windows.
- Nuevo: haz clic en el recuadro del túnel del PC cuando diga Necesita reinicio para reiniciar el túnel.
- Nuevo: haz clic en un problema en la línea de estado para ir al registro de actividad; logs/core.log en él abre ese archivo.
- Nuevo: la ventana de actualización pide una estrella en GitHub cada vez.
- Cambiado: toml 1.2.2, toml_edit 0.25.20 y toml_parser 1.1.6.
- Cambiado: cada línea del registro de actividad, del registro de configuración, de la línea de estado y de las notificaciones empieza con mayúscula. Ctrl+A selecciona solo el registro, y la barra de progreso se queda arriba al desplazarte.

## 2.0.4 (2026-11-20)

**Por qué actualizar:** las etiquetas y líneas de estado de la ventana empiezan con mayúscula, en todos los idiomas.

- Cambiado: las líneas de estado, los estados de los diálogos, los pasos de configuración y el texto de la bandeja ahora empiezan con mayúscula (por ejemplo "Comprobando", "Sin túnel", "Próxima comprobación automática"), en los 9 idiomas.
- Documentación: el README enumera con mayúsculas las redes en las que funciona Reality Hop, en inglés y en las traducciones.
- Cambiado: url 2.5.9, form_urlencoded 1.2.3, walkdir 2.5.1 y, en compilaciones de Linux, zbus 6.5.0.

## 2.0.3 (2026-11-20)

**Por qué actualizar:** la ventana se abre con un tamaño que lo muestra todo, y una actualización que inicias tú ya no muestra sus notas dos veces.

- Corregido: la ventana se abría un poco baja, con barra de desplazamiento. Ahora crece hasta ajustarse la primera vez que se dibuja, sin salirse de la pantalla.
- Corregido: tras instalar una actualización con el botón Actualizar, Reality Hop vuelve a la página principal. Las novedades solo aparecen tras una actualización automática.
- Corregido: en un Mac, cada actualización dejaba un Reality Hop más en las aplicaciones recientes del Dock. Ahora las actualizaciones conservan la misma carpeta de la aplicación.
- Documentación: ayuda paso a paso para el primer arranque en un Mac (Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente), en el README, la guía de solución de problemas y las notas de la versión.
- Cambiado: cc 1.11.3 y, en compilaciones de Linux, zcheapstr 1.4.0 y zruntime 0.2.4.

## 2.0.2 (2026-11-19)

**Por qué actualizar:** tras una actualización Reality Hop ahora te avisa y muestra qué cambió, y el icono de la bandeja vuelve a coincidir con la ventana.

- Nuevo: la primera vez que abres Reality Hop tras una actualización, muestra qué cambió desde la versión que tenías.
- Nuevo: tras una actualización automática en segundo plano, una notificación dice qué versión está instalada.
- Nuevo: la página de bienvenida de la configuración y la ventana de novedades piden una estrella en GitHub, con un enlace.
- Corregido: el icono de la bandeja volvía a un resultado anterior después de que la ventana comprobara los nodos, así que no coincidían.
- Cambiado: la descarga de Windows ocupa unos 220 KB menos. Reality Hop ya no incluye funciones de Tauri que nunca usa.
- Documentación: nuevas capturas en los 9 idiomas.
- Cambiado: serde_with 3.25.0 y, en compilaciones de Linux, zbus 6.4.0 y zcheapstr 1.3.0.

## 2.0.1 (2026-11-19)

**Por qué actualizar:** Reality Hop ejecuta menos comandos en segundo plano en Windows, así que los analizadores de seguridad tienen menos motivos para marcarlo.

- Cambiado: en Windows, Reality Hop busca y detiene sus copias antiguas, vigilantes y monitores de PIA mediante el propio Windows, no con PowerShell y WMI.
- Cambiado: en Windows, un PC sin la tarea de arranque ya no pregunta por ella al Programador de tareas en cada inicio. La respuesta se guarda en `this-pc.json`.
- Corregido: la ventana principal muestra "PC + Router" con R mayúscula.
- Documentación: las insignias del README tienen esquinas redondeadas en los 9 idiomas.
- Cambiado: pin-project-lite 0.2.18, y la compilación revisa las dependencias con cargo-deny 0.22.0.

## 2.0.0 (2026-11-19)

**Por qué actualizar:** Reality Hop se ha rehecho en Rust: una descarga mucho más pequeña, con los mismos nodos, ajustes y configuración del router.

- Cambiado: toda la aplicación está reescrita en Rust con [Tauri](https://github.com/tauri-apps/tauri). La descarga de Windows ocupa 12 MB en vez de 43 MB, y cada imagen de disco de Mac de 4.2 a 4.6 MB en vez de 15 a 16 MB.
- Cambiado: en Windows, la instalación es un solo `RealityHop.exe`, sin carpeta `app-<version>` que desempaquetar. Una actualización cambia el exe en su sitio.
- Cambiado: la ventana y el vigilante en segundo plano funcionan en un solo proceso. Abrir Reality Hop mientras el vigilante está en marcha abre su ventana.
- Cambiado: un nuevo aspecto con esquinas redondeadas y paneles flotantes en la ventana, los diálogos y el asistente de configuración.
- Se conserva: una actualización desde 1.x conserva tus ajustes, nodos, bóveda, historial, registros, configuración del router, inicio al iniciar sesión e inicio al arrancar. No hay que configurar nada de nuevo.
- Nuevo: en un Mac, iniciar Reality Hop desde la imagen de disco ahora te pide que lo arrastres primero a Aplicaciones. Un elemento de inicio que apunta a la imagen de disco deja de funcionar tras un reinicio.
- Nuevo: en un Mac, si se movió Reality Hop a otra carpeta, su elemento de inicio apunta al nuevo sitio en el siguiente arranque.
- Nota: en Windows, la ventana usa Microsoft Edge WebView2. Forma parte de Windows 11 y del Windows 10 actual.
- Documentación: nuevas capturas en los 9 idiomas y una guía de compilación para el código en Rust. El código en Python, sus archivos de compilación y las herramientas de compilación en Python se han quitado del repositorio; las comprobaciones de la versión y la compilación de sing-box para el router ahora funcionan en Rust (`rust/tools`). La 1.7.2 y anteriores siguen en las versiones publicadas y en el historial de git.

## 1.7.2 (2026-11-17)

**Por qué actualizar:** el Split Tunnel de PIA se configura solo en Windows, Francia tiene una opción de DNS que funciona y las actualizaciones llegan antes.

- Nuevo: en Windows, Reality Hop añade por sí mismo rh-core.exe y rh-test.exe al Split Tunnel de PIA como Bypass VPN. Tus propias reglas se quedan, y al desinstalar solo se quitan las suyas. Los pasos manuales y las capturas siguen en la documentación para otras aplicaciones VPN y por si falla.
- Nuevo: la primera configuración pregunta, después del idioma, si vives en Francia. Quad9 deja de dar servicio en Francia el 24 de noviembre de 2026 por una orden judicial de París; "Sí" cambia las configuraciones del PC y del router a Cloudflare (1.1.1.1).
- Nuevo: Mostrar candidatos sigue probando los siguientes nodos que responden en el 443 hasta que funcionan 6 o no queda ninguno.
- Cambiado: la búsqueda de actualizaciones de la aplicación se hace 2 minutos después de iniciar sesión y luego cada 6 horas (antes 15 minutos y luego a diario). Cada búsqueda es 1 llamada a la API de GitHub; el límite es de 60 por hora y por IP.
- Cambiado: la aplicación de Mac deja fuera bibliotecas de imagen que nunca usa, y la imagen de disco usa una compresión más fuerte (LZMA): una descarga más pequeña.
- Cambiado: la compilación prueba cada chip de Mac en cuanto termina su propia compilación, así que una versión se completa antes.
- Corregido: en un Mac, tras una actualización la copia nueva eliminaba la antigua al momento en vez de 10 minutos después, cuando la antigua aún podía estar cerrándose.
- Documentación: consigue PIA para Mac en su web, no en la Mac App Store: la versión de la App Store no tiene Multi-Hop ni Split Tunnel.

## 1.7.1 (2026-11-17)

**Por qué actualizar:** los pasos de instalación en todos los idiomas ahora incluyen el Mac.

- Corregido: los README traducidos solo nombraban la descarga de Windows. Ahora cada uno menciona los archivos `.dmg` para Apple silicon e Intel y macOS 15 o posterior.
- Corregido: la guía de compilación ahora dice que cada versión tiene el exe y las dos imágenes de disco de Mac, con un SHA-256 para cada una.

## 1.7.0 (2026-11-17)

**Por qué actualizar:** Reality Hop ahora funciona en Mac, con Apple silicon e Intel, con el kill switch de PIA activado.

- Nuevo: aplicación para macOS (macOS 15 o posterior). Cada versión tiene `RealityHop-mac-apple-silicon.dmg` y `RealityHop-mac-intel.dmg`: arrastra Reality Hop a Aplicaciones. Guarda sus datos en la Biblioteca de tu usuario, arranca al iniciar sesión sin contraseña de administrador, muestra el vigilante en la barra de menús y se actualiza sola desde la versión publicada.
- Nuevo: en un Mac, Reality Hop se añade a la lista Split Tunnel de PIA (Bypass VPN) y mantiene allí las direcciones de los 6 nodos, así que el kill switch de PIA y el Advanced Kill Switch siguen activados. Los nodos nuevos se añaden antes de que el túnel cambie a ellos y los antiguos se quitan después; tus propias reglas se quedan.
- Nuevo: Comprobar PIA en un Mac avisa cuando otra aplicación de DNS (como NextDNS) está activa, porque impide resolver cualquier nombre mientras PIA está conectada.
- Corregido: mientras Reality Hop está detenido, un cambio de nodo o un reinicio ya no arranca el túnel; los nodos nuevos se usan en el siguiente Iniciar.
- Corregido: cuando una consulta de nombre no recibe respuesta, las descargas van primero por el túnel durante 10 minutos en vez de esperar 30 segundos cada vez.
- Corregido: las ubicaciones de los nodos elegidos durante la configuración se rellenan en la primera comprobación en vez de quedarse en "?".
- Cambiado: en un Mac la ventana dice "Mac" donde Windows dice "PC", en los 9 idiomas.

## 1.6.2 (2026-11-16)

**Por qué actualizar:** en persa y árabe, las versiones de sing-box como 1.15.0-alpha.13 ahora se leen bien.

- Corregido: en persa y árabe, las versiones con sufijo (1.15.0-alpha.13) salían con las partes cambiadas de orden en la barra lateral, Ajustes, la ventana de actualización del router y la línea de estado. Ahora se marcan de izquierda a derecha.
- Documentación: nuevas capturas en los 9 idiomas, con una nueva disposición de galería.

## 1.6.1 (2026-11-16)

**Por qué actualizar:** la ventana ahora dice cuándo no se puede contactar con el router, en vez de mostrar resultados antiguos del router como si fueran actuales.

- Corregido: fuera de la red del router, las partes del router en la ventana no mostraban nada o mostraban datos antiguos. Ahora el recuadro del túnel del router muestra "No conectado", la tarjeta de dispositivos del router muestra "Router no conectado", y la barra lateral lo muestra debajo de la versión de sing-box del router. Los tres se borran en la siguiente comprobación cuando el router vuelve a responder.

## 1.6.0 (2026-11-15)

**Por qué actualizar:** el router ya puede usar un sing-box actual, compilado lo bastante pequeño para su memoria flash, en vez del 1.9.7 de GL.iNet.

- Nuevo: la compilación de sing-box para router de Reality Hop (routers arm64). El mismo código oficial, sin todo lo que el router no usa: 18 MB en vez de 27 MB. Versión estable (1.14.4) y de prueba (1.15.0-alpha.13).
- Nuevo: Reality Hop busca una nueva compilación para el router una vez al día y pregunta antes de actualizarlo. La actualización comprueba el SHA-256, prueba la nueva compilación con la configuración del router, guarda la antigua en la RAM del router y la restaura si la nueva no arranca.
- Nuevo: en Ajustes se elige el canal del router: Igual que este PC, Estable o versiones de prueba. La barra lateral muestra la versión de sing-box en el PC y en el router.
- Cambiado: Enviar al router manda la configuración en el formato que lee el sing-box del router (el formato 1.12+ para compilaciones nuevas, el antiguo para el paquete de GL.iNet). El DNS sigue siendo Quad9 sobre HTTPS por el túnel.
- Nota: la página Plug-ins del router sigue mostrando el paquete 1.9.7 de GL.iNet. La barra lateral muestra la versión que se ejecuta de verdad. Consulta router-core/README.md.

## 1.5.8 (2026-11-14)

**Por qué actualizar:** "en uso por Router" ahora aparece justo después de un cambio de nodo, y Buscar actualizaciones se puede pulsar una y otra vez.

- Corregido: tras Sustituir todos, un arreglo, Enviar al router o Rescate, las tablas no mostraban el nodo del router hasta el siguiente Comprobar ahora. La aplicación ahora pregunta al router justo después del envío, y otra vez 20 s más tarde por si el router cambió de nodo.
- Cambiado: Buscar actualizaciones se puede pulsar siempre y pregunta a GitHub en cada clic. La respuesta sale debajo de los botones, con la hora, en vez de en un cuadro que había que cerrar.

## 1.5.7 (2026-11-14)

**Por qué actualizar:** las tablas de nodos ahora se muestran bien cuando el PC y el router usan el mismo nodo.

- Corregido: cuando el PC y el router usaban el mismo servidor, solo se mostraba "en uso por PC". Ambas tablas muestran ahora "en uso por PC y Router".
- Corregido: las tablas identificaban el nodo activo por el nombre de la ranura, así que podía marcarse una ranura con el mismo nombre pero otro servidor. Ahora se comparan por la dirección del servidor.
- Cambiado: Comprobar ahora también pregunta al router qué nodo usa, con una sola petición rápida. Solo lo hace cuando el router está accesible y no prueba nodos.

## 1.5.6 (2026-11-14)

**Por qué actualizar:** el registro de actividad y los informes de problemas se quedan completamente en inglés, para que el soporte pueda leerlos en cualquier idioma.

- Corregido: en persa, árabe y las demás traducciones, la comprobación de nodos escribía "PC tunnel" y "Router devices" en el registro de actividad en el idioma elegido. Ahora los escribe en inglés, como el resto del registro.

## 1.5.5 (2026-11-14)

**Por qué actualizar:** las tablas de nodos ahora muestran por qué sitio web hace pasar tu tráfico cada nodo.

- Nuevo: una columna FACHADA en las tablas de nodos de la pestaña principal nombra el sitio por el que se hace pasar el nodo, por ejemplo Cloudflare, Yahoo, Apple o Microsoft. La ventana de detalles del nodo sigue mostrando la dirección completa.

## 1.5.4 (2026-11-13)

**Por qué actualizar:** con algunos tamaños de ventana, abrir Ajustes congelaba la ventana y usaba medio núcleo de CPU. Ya no ocurre.

- Corregido: los recuadros del resumen podían cambiarse el tamaño unos a otros en un bucle sin fin cuando un texto quedaba justo en el límite de un salto de línea (por ejemplo, una ventana de 1300 px de ancho y 1000 px de alto o menos). La ventana se congelaba entonces al abrir Ajustes.

## 1.5.3 (2026-11-13)

**Por qué actualizar:** Reality Hop ya habla 9 idiomas, prueba 50 candidatos en vez de 40, y una prueba de nodos ya no puede fallar ni colgarse por un puerto ocupado, un PC lento o una descarga atascada.

- Nuevo: 9 idiomas: inglés, español, chino simplificado, ruso, ucraniano, persa, árabe, turco y vietnamita. Elige uno en el primer arranque; cámbialo en Ajustes → Idioma. El persa y el árabe se leen de derecha a izquierda. El registro de actividad y los informes de problemas siguen en inglés.
- Nuevo: guías traducidas en docs/lang, con enlaces al principio del README.
- Cambiado: cada escaneo prueba los 50 candidatos más rápidos en vez de 40. Un ajuste guardado de 40 (el antiguo valor por defecto) pasa a 50 una vez.
- Cambiado: la prueba de nodos hace 10 comprobaciones a la vez en vez de 5 y empieza en cuanto la instancia de prueba está lista, no tras 2 s fijos.
- Corregido: en un PC lento la instancia de prueba podía tardar más de 2 s en arrancar; entonces fallaban todos los nodos y podían sustituirse nodos que funcionaban.
- Corregido: la prueba de nodos usaba puertos locales fijos; si otro programa o una segunda prueba ocupaba uno, fallaba toda la prueba. Ahora elige puertos libres.
- Corregido: una descarga que solo goteaba (como hacen algunos filtros) no tenía límite de tiempo y podía retener una comprobación durante horas. Ahora toda descarga de GitHub se detiene tras un tiempo fijado y prueba la siguiente fuente.
- Corregido: el registro de actividad de la ventana crecía sin límite si se dejaba abierta días; ahora guarda las últimas 2000 líneas.
- Cambiado: el registro del vigilante ahora muestra el resultado de la nueva comprobación a los 30 s de fallar un nodo.
- Seguridad: la compilación usa softprops/action-gh-release 3.0.4, y la comprobación de la versión ahora rechaza cualquier GitHub Action que no esté en su versión más nueva.

## 1.5.2 (2026-11-09)

**Por qué actualizar:** pruebas de velocidad más rápidas, Sustituir todos conserva tus nodos rápidos, y el vigilante en segundo plano vuelve después de que lo cierres.

- Corregido: tras Salir en el menú de la bandeja, abrir Reality Hop no volvía a arrancar el vigilante en segundo plano (ni su icono en la bandeja). Ahora sí, cuando "ejecutar en segundo plano al iniciar sesión" está activado.
- Corregido: Sustituir los 6 en Candidatos sustituía todas las ranuras aunque hubiera menos candidatos rápidos, y podía poner nodos que no devolvieron nada en la prueba de velocidad. Ahora usa solo nodos que alcanzan la velocidad mínima y sustituye solo esa cantidad de ranuras; un nodo sin respuesta cuenta como 0 Mbps.
- Corregido: Candidatos no se cerraba tras Sustituir todos cuando la comprobación se hacía mientras el túnel reiniciado aún arrancaba. Ahora espera al túnel, se cierra siempre y muestra una ranura fallida en la ventana principal.
- Corregido: la ventana a veces comprobaba el túnel del PC dos o tres veces tras una acción: el vigilante le devolvía su propio resultado anterior.
- Cambiado: la prueba de velocidad mide primero hasta 8 nodos a la vez; solo los nodos que no puede juzgar tienen una prueba propia. Un escaneo de 40 nodos tarda unos 35 s en vez de 41 a 56 s.
- Cambiado: la regla de Split Tunnel de PIA para rh-core.exe solo hace falta cuando All Other Apps está en Use VPN. La configuración y las guías ahora lo dicen.

## 1.5.1 (2026-11-09)

**Por qué actualizar:** Reality Hop ahora elige los nodos por velocidad de descarga, no solo por ping, así que tu VPN ya no va por un nodo que da de 1 a 5 Mbps.

- Corregido: el nodo con el ping más bajo siempre recibía el tráfico, aunque descargara a 1 o 5 Mbps. Cada búsqueda de nodos (Sustituir, Sustituir todos, Candidatos, Rescate, la primera configuración) ahora también mide la velocidad de descarga por cada nodo que funciona y pone primero los que alcanzan al menos 100 Mbps.
- Cambiado: cuando tu línea es más lenta que 100 Mbps, un nodo necesita el 70% del nodo más rápido visto en las últimas 24 horas (al menos 50 Mbps). En una línea de 100 Mbps el mejor nodo da unos 93 Mbps, así que un 100 fijo rechazaría todos los nodos.
- Cambiado: cada 6 horas la comprobación en segundo plano también mide los nodos en uso. Un nodo por debajo del mínimo en dos pruebas seguidas se sustituye por un repuesto que lo alcance; si no hay tal repuesto, no cambia nada. Cada prueba descarga hasta unos 75 MB por nodo.
- Cambiado: el mínimo es `min_mbps` en settings.json (100 por defecto; 0 desactiva la prueba de velocidad).
- Cambiado: la configuración y la guía de VPN ahora muestran la regla de Split Tunnel de PIA: rh-core.exe en Bypass VPN. Sin ella la VPN no puede conectarse.

## 1.5.0 (2026-11-09)

**Por qué actualizar:** cierra una inyección de comandos en la configuración, mantiene los nombres de sitios web fuera de los informes de problemas y acelera los reinicios del túnel y las comprobaciones.

- Seguridad: un nombre de carpeta o de usuario con un apóstrofo tipográfico (’) cerraba un comando de PowerShell entre comillas. La instalación fallaba entonces con "the UAC prompt was declined", y un nombre de carpeta preparado podía ejecutar su propio comando con derechos de administrador. Ahora se escapan todos los caracteres de comillas.
- Seguridad: el informe de problemas dejaba legibles los nombres de sitios web que terminan en .sh, .md, .py, .zip, .pub o .new (crt.sh, por ejemplo). Ahora se sustituyen como cualquier otro sitio web.
- Corregido: Añadir clave al router no guardaba la clave de host del router cuando la carpeta de instalación tenía un espacio en la ruta (la predeterminada C:\Program Files), y no se ejecutaba en absoluto desde una carpeta con un & en el nombre.
- Corregido: en compilaciones nuevas de Windows Reality Hop no podía saber qué programa ocupa el puerto 2080. Ahora lee la propia lista de puertos en escucha de Windows.
- Corregido: con las funciones de router activadas y sin rh-core, sustituir un nodo muerto se detenía con el error 'ms'.
- Corregido: en un arranque lento el interruptor "Iniciar el túnel al arrancar" aparecía apagado y la versión de sing-box quedaba en blanco.
- Corregido: Buscar actualizaciones congelaba la ventana de Ajustes hasta que GitHub respondía.
- Cambiado: el reinicio del túnel es más rápido (de 5.5 s a 0.5 s en una prueba sin el inicio al arrancar).
- Cambiado: Comprobar ahora consulta la dirección de salida una vez, mientras se prueban los nodos (de unos 3 s a 1 s en una prueba).
- Cambiado: la comprobación en segundo plano prueba cada nodo una vez, no dos, y ya no consulta la dirección de salida.
- Cambiado: la animación del botón Actualizar usa más o menos un tercio del tiempo de procesador de antes.

## 1.4.4 (2026-11-06)

**Por qué actualizar:** el registro ahora muestra cuándo ha terminado una acción.

- Cambiado: cada acción de la ventana termina con una línea en el registro, "done (N s)" o "cancelled", así que una comprobación terminada ya no parece atascada.

## 1.4.3 (2026-11-05)

**Por qué actualizar:** la ventana y el icono de la bandeja ahora muestran siempre el mismo estado de los nodos.

- Corregido: con la ventana abierta, su icono en la barra de tareas conservaba un resultado antiguo después de que el vigilante volviera a probar los nodos o reiniciara el túnel, así que podía salir en rojo y la bandeja en verde. La ventana ahora vuelve a comprobar en cuanto la bandeja muestra algo distinto.
- Corregido: cuando los nodos habían cambiado desde el último cierre de la ventana, esta se abría con los resultados de los nodos antiguos. Ahora empieza en "comprobando".
- Cambiado: los botones bajo Ajustes (Buscar actualizaciones, Ejecutar la configuración de nuevo, Cambiar router, Desinstalar) tienen un contorno que se pone rojo al pasar el ratón.
- Cambiado: las propiedades del archivo exe ahora incluyen una descripción.

## 1.4.2 (2026-11-04)

**Por qué actualizar:** corrige el cuadro de error que algunas personas vieron al actualizar a 1.4.1, mantiene al día el icono de la bandeja tras una reparación y hace menos cosas que los entornos de prueba de los antivirus marcan.

- Corregido: al actualizar desde 1.4.0 podía salir "Error -5 while decompressing data". La copia que pasa la instalación a la carpeta de programas ahora detiene primero los demás procesos de Reality Hop y los arranca de nuevo desde el exe nuevo. Toda actualización los detiene ahora antes de cambiar el exe.
- Corregido: después de que el vigilante sustituyera un nodo muerto o reiniciara el túnel del PC, el icono de la bandeja seguía mostrando los nodos antiguos y muertos hasta la siguiente comprobación de cada hora. Ahora prueba los nodos en uso y actualiza el icono al momento.
- Corregido: en algunos PC la instalación fallaba con "Access is denied" al mover la nueva carpeta del programa a su sitio (un antivirus aún leía los archivos nuevos). Reality Hop ahora espera al análisis y, si hace falta, mueve los archivos uno a uno.
- Corregido: la reparación de la entrada del Panel de control ya no depende de que la limpieza de archivos antiguos salga bien.
- Las herramientas de seguridad tienen menos que marcar:
  - rh-core comprueba los certificados con la lista raíz de Mozilla del propio sing-box (sing-box 1.12 o posterior), así que Windows ya no añade certificados raíz por él.
  - Las descargas usan la lista raíz de Mozilla incluida en Reality Hop, no una petición web de PowerShell, en un Windows recién instalado.
  - Los pasos que necesitan derechos de administrador se ejecutan como texto legible de PowerShell, no como un comando codificado.
  - El proceso del túnel se comprueba y se detiene directamente, no con `tasklist` y `taskkill`. La comprobación también es más rápida.

## 1.4.1 (2026-11-04)

**Por qué actualizar:** Reality Hop arranca unos 90 segundos antes tras iniciar sesión, se abre en una fracción de segundo y se desinstala limpiamente.

- Inicio más rápido al iniciar sesión: el vigilante en segundo plano arranca ahora desde una tarea del Programador de tareas unos segundos después de iniciar sesión, no desde la carpeta Inicio (unos 90 s después en un PC ocupado). Se ejecuta como tú, sin elevación. La primera comprobación de nodos sigue esperando 90 s, así que una red que aún no está lista no cuenta como nodos muertos.
- Apertura más rápida: Reality Hop funciona ahora desde su carpeta de programa (`RealityHop.exe` más `app-<version>`), así que no se desempaqueta nada en `%TEMP%` en cada inicio. Una ventana se abre en unos 0.3 s en vez de 1 s o más, y el primer inicio tras una actualización ya no espera unos 13 s al análisis antivirus de los archivos desempaquetados.
- Corregido: un vigilante en marcha mucho tiempo podía perder sus archivos desempaquetados por un limpiador de temporales, y las actualizaciones del router fallaban entonces con "No such file or directory".
- Las actualizaciones siguen llegando como un solo `RealityHop.exe`. Reality Hop comprueba su SHA-256 y luego el exe nuevo pone su carpeta de programa junto a la que está en uso. El primer inicio tras esta actualización convierte tu instalación por sí solo.
- El túnel del PC funciona ahora con prioridad normal, no por debajo de lo normal. A las instalaciones existentes se les pregunta una vez (un aviso UAC).
- Corregido: desinstalar con la ventana de Reality Hop abierta dejaba la carpeta del programa. La desinstalación ahora detiene primero todos los procesos de Reality Hop, y también quita lo que Windows guarda sobre la aplicación (entrada del icono de la bandeja, caché del menú Inicio, caché de nombres, contador de uso).
- Corregido: una instalación hecha por 1.0.x conservaba una entrada del Panel de control que apuntaba a una carpeta que ya no existe, así que "Desinstalar un programa" fallaba. La entrada se repara la primera vez que se abre la ventana.
- Corregido: en un Windows recién instalado la configuración podía fallar con "CERTIFICATE_VERIFY_FAILED". Reality Hop ahora deja que Windows descargue el certificado raíz que falta y lo intenta de nuevo.
- Los diálogos de desinstalación muestran el icono de Reality Hop, no la pluma de Tk.
- Documentación: Panel de control > Programas > Desinstalar un programa aparece como forma de desinstalar.

## 1.4.0 (2026-11-02)

**Por qué actualizar:** sustituir un nodo ahora siempre reinicia el túnel del PC, y un nodo que acaba de morir en tu túnel no se vuelve a ofrecer.

- Corregido: cuando no se podía contactar con el router, "Arreglar este nodo", "Sustituir todos" y los botones de Candidatos se detenían antes de reiniciar el túnel del PC. Ahora el túnel del PC se reinicia igualmente, y el estado dice que el router no se actualizó.
- Corregido: un nodo que fallaba en tu túnel del PC podía volver como candidato justo después de sustituirlo. Ahora esos nodos se omiten 12 horas, o hasta que vuelvan a funcionar en tu túnel.
- Candidatos hace ping y prueba los 40 más rápidos por sí solo al abrirse. El botón "Probar los 40 más rápidos" ya no está; "Ping y prueba de nuevo" hace ambas cosas.
- "Poner los elegidos en ranuras" ahora reinicia el túnel, comprueba las ranuras y cierra Candidatos cuando funcionan, como los demás botones de sustitución.
- La lista de elegidos en Candidatos muestra flechas de verdad (vless-1 ← nodo).

## 1.3.9 (2026-11-02)

**Por qué actualizar:** poner un nodo en una ranura desde Candidatos ahora tiene efecto al momento.

- Corregido: "Poner este en vless-N" (clic derecho en Candidatos) y los botones vless-1 a vless-6 solo escribían las configuraciones. Ahora reinician el túnel, comprueban la ranura y cierran la ventana cuando el nodo funciona.

## 1.3.8 (2026-11-02)

**Por qué actualizar:** el desplazamiento con el panel táctil funciona, y sustituir nodos desde Candidatos solo pone nodos que funcionan.

- Corregido: un panel táctil no podía desplazar la ventana cuando era demasiado pequeña para su contenido.
- Corregido: "Sustituir los 6 por los 6 mejores" en Candidatos podía poner nodos sin probar que no funcionaban. Ahora usa solo nodos probados que funcionan y prueba primero cuando han pasado muy pocos.
- Corregido: "Sustituir los 6 por los 6 mejores" ahora reinicia el túnel, comprueba cada ranura, cambia una vez más un nodo que falla y cierra la ventana cuando todos funcionan.

## 1.3.7 (2026-10-31)

**Por qué actualizar:** la ventana se abre sin parpadear.

- Corregido: la ventana y los diálogos parpadeaban dos veces al abrirse. Ahora aparecen una vez, dibujados por completo.

## 1.3.6 (2026-10-31)

**Por qué actualizar:** una carpeta de instalación más ordenada.

- Los iconos de la bandeja ahora van en su propia carpeta `tray-icons`. Los antiguos de la carpeta principal se eliminan automáticamente.

## 1.3.5 (2026-10-30)

**Por qué actualizar:** correcciones de seguridad en la conexión con el router y en el instalador, las acciones esperan su turno y el vigilante en segundo plano usa menos memoria.

- Seguridad: la clave de host SSH del router ahora se comprueba de verdad. En una carpeta con un espacio en el nombre, como Program Files, nunca se guardaba, así que otro dispositivo en la dirección del router pasaba inadvertido.
- Seguridad: cuando otro PC o el router cambia los nodos del router, este PC solo sigue nodos que pasan las mismas comprobaciones que la lista pública de nodos, y no toma nada más de la configuración del router.
- Seguridad: los programas de Windows se inician por su ruta completa, así que un archivo con el mismo nombre en la carpeta Descargas no puede ejecutarse en su lugar.
- Seguridad: los informes de problemas también ocultan nombres de sitios web sin puerto, nombres comodín, identificadores cortos y carpetas de otros usuarios.
- Seguridad: la compilación usa herramientas y acciones con versión fijada.
- Las acciones ahora hacen cola. Pulsa Actualizar, o cualquier otra cosa, durante una comprobación y se ejecuta cuando esta termina.
- Hacer clic fuera de un nodo quita su resaltado.
- El vigilante en segundo plano no carga código de ventana y devuelve su memoria a Windows mientras está inactivo.
- Desinstalar con "conservar mis ajustes" ahora elimina el programa, y una instalación posterior arranca con normalidad.
- Desinstalar eliminando tus datos y con el túnel del router apagado también quita la clave de este PC del router.
- Corregido: guardar podía fallar mientras el otro proceso leía el mismo archivo, la autorreparación del router podía quedarse bloqueada hasta un reinicio, Iniciar podía dejar apagado el inicio al arrancar en Windows no inglés, y la caché de iconos de la bandeja podía crecer sin límite.

## 1.3.4 (2026-10-30)

**Por qué actualizar:** el icono de la bandeja ahora coincide con la ventana.

- Mientras la ventana está abierta, el icono de la bandeja muestra el mismo anillo de nodos y el mismo estado que la ventana, y conserva ese resultado después de cerrarla. Antes seguía mostrando la última comprobación de cada hora.

## 1.3.3 (2026-10-30)

**Por qué actualizar:** cambiar el tamaño de la ventana es fluido, y no se corta nada cuando es estrecha.

- Cambiar el tamaño ya no va a tirones. El contenido se coloca en su sitio cuando haces una pausa al arrastrar.
- En una ventana estrecha, los textos de los recuadros se parten en líneas, las tablas de nodos mantienen legible el estado y los contadores de 24 horas pasan a su propia línea. La etiqueta de estado se oculta cuando los botones de la cabecera necesitan el sitio. El ancho mínimo de la ventana es ahora 1060.
- El botón Actualizar tiene una serpiente RGB a su alrededor y un brillo que pasa por encima.
- Un rojo más oscuro en toda la aplicación. Los enlaces y los estados de error conservan sus colores más vivos, así que siguen siendo fáciles de leer.
- El botón Actualizar vuelve a mostrar su texto emergente.

## 1.3.2 (2026-10-29)

**Por qué actualizar:** la ventana principal ahora se puede hacer más pequeña.

- La ventana se reduce hasta 1000x560. Cuando es más baja que su contenido, la barra lateral y la zona principal se desplazan, cada una por su cuenta, con la rueda del ratón o una barra de desplazamiento.

## 1.3.1 (2026-10-29)

**Por qué actualizar:** la página de bienvenida de la configuración explica mejor dónde ayuda Reality Hop.

- La página de bienvenida nombra más sitios que bloquean las VPN: Wi-Fi pública y países que filtran internet, como China, Rusia o Irán. Su sitio de fachada de ejemplo es cloudflare.com.
- También te recuerda comprobar que se permite usar una VPN en el país en el que estás.

## 1.3.0 (2026-10-29)

**Por qué actualizar:** los pasos del router solo se ejecutan en la red de tu propio router, las actualizaciones muestran qué cambió en una ventana clara y cada botón se explica a sí mismo.

- **Solo tu router.** Antes de cada paso del router (Enviar, Probar en el router, Comprobar ahora, las reparaciones en segundo plano), Reality Hop comprueba que este PC está en la red de su propio router: la dirección del router debe responder, con la dirección de hardware que tenía cuando se configuró. Fuera de casa los pasos del router se omiten al momento, en vez de esperar a que se agote el tiempo, y no se envía nada al router de otra red. El túnel del PC sigue funcionando.
- **Cambiar router** en Ajustes: para un router nuevo o restablecido. Olvida el antiguo y abre los pasos del router de la configuración.
- **Ventana de actualización.** Una nueva versión abre una ventana al iniciar con lo que cambió en cada versión desde la tuya, y **Instalar actualización** o **Más tarde**. El botón Actualizar se queda arriba.
- **Ayuda al pasar el ratón.** Cada botón muestra lo que hace cuando mantienes el ratón encima.
- **Probar túnel del PC** en Candidatos: después de poner nodos en las ranuras y reiniciar, prueba el túnel del PC sin volver a la ventana principal.
- Las rutas de menú en la aplicación usan flechas (Ajustes → Multi-Hop).

## 1.2.0 (2026-10-28)

**Por qué actualizar:** Reality Hop se compila ahora con el Python y las herramientas de compilación más nuevos, y cada versión se revisa para eso antes de salir.

- Compilado con Python 3.15 (antes 3.14), los PyInstaller y Pillow más nuevos y las GitHub Actions más nuevas (Node.js 24).
- Una versión ya no puede salir con herramientas anticuadas: una comprobación de las herramientas de compilación se ejecuta primero en el flujo de publicación y antes de enviar una etiqueta de versión, y detiene la publicación hasta que se actualicen.

## 1.1.4 (2026-10-28)

**Por qué actualizar:** los informes de problemas son más fáciles de leer, para ti y para quien mire el issue.

- **Informar de un problema** se organiza en secciones claras: una tabla de configuración, luego cada problema encontrado en los registros por orden de tiempo, luego los registros del vigilante, la ventana y el motor del túnel, y al final una clave de lo que se ocultó.
- El registro del motor del túnel muestra cada error repetido una vez, con cuántas veces ocurrió y desde cuándo, en vez de muchas líneas casi idénticas. Se omiten los identificadores de conexión y los números de puerto locales.
- La ventana del informe dice "redacted" en lugar de los datos personales que quita.

## 1.1.3 (2026-10-28)

**Por qué actualizar:** varios PC pueden compartir un router sin sobrescribirse, y un programa que bloquea el puerto 2080 se nombra al momento.

- **Varios PC, un router.** El router guarda ahora el conjunto de nodos y la lista de dispositivos en uso. Cuando otro PC hizo un envío (o el router se reparó solo), Comprobar ahora, Probar en el router, un arreglo y cada comprobación en segundo plano llevan los nodos del router a ambas configuraciones y al túnel del PC, en vez de enviar encima el conjunto más antiguo de este PC. Un envío sustituye los 6 nodos del router; nada se añade dos veces. La lista de dispositivos también se comparte: defínela una vez en cualquier PC.
- El recuadro del router dice "Config. antigua" solo cuando este PC tiene cambios que el router aún no usa.
- **Túnel del PC bloqueado por otro programa en el puerto 2080.** Reiniciar ya no da vueltas un minuto para acabar en "did not come back"; dice al momento qué programa ocupa el puerto y qué hacer. La configuración ahora elimina el túnel de las compilaciones de prueba anteriores a 1.0 (`sb-core.exe`, iniciado al arrancar por su propia tarea programada), en el mismo aviso UAC.

## 1.1.2 (2026-10-28)

**Por qué actualizar:** Reality Hop sigue encontrando nodos cuando GitHub está bloqueado donde estás, y el resumen se lee mejor.

- **Lista de nodos cuando GitHub está bloqueado.** Las fuentes se prueban en este orden: GitHub directo, GitHub por tu propio túnel (basta un nodo que funcione), los espejos de jsDelivr, el router (solo con las funciones de router activadas) y luego la última copia buena guardada en disco. También cubre una descarga que se atasca a la mitad, como hacen los filtros DPI.
- **Las actualizaciones de sing-box y de la aplicación** también se reintentan por el túnel. La comprobación SHA-256 no cambia.
- **Arreglar: probar nodos en línea** recurre a los nodos que funcionaron antes cuando la lista en línea no está accesible o no tiene ningún nodo que funcione, en vez de detenerse con un error.
- **Solo PC:** una descarga fallida de la lista de nodos ya no intenta contactar con el router por SSH (hasta 10 s perdidos).
- Cada escaneo guarda solo las líneas utilizables de la lista de nodos de 18 MB (unos 4.5 MB).
- **Resumen:** "Pulsa Probar en el router" en el recuadro del router es ahora un enlace que ejecuta la prueba; "pulsa Enviar al router" ejecuta el envío. La leyenda y los contadores van con mayúscula (PIA caída, Nodo sustituido, Reinicio del túnel; Caídas de PIA, Sustituciones, Reinicios, Rescates), igual que los textos de los recuadros (Las comprobaciones de cada hora esperan mientras esta ventana está abierta).

## 1.1.1 (2026-10-28)

**Por qué actualizar:** acciones más claras para arreglar nodos, un arreglo nuevo con nodos que funcionaron antes, una leyenda legible de 24 horas y la nueva licencia.

- **Licencia:** ahora CC BY-NC-ND 4.0 en vez de PolyForm Noncommercial 1.0.0. Puedes compartir Reality Hop sin cambios y con créditos (Reality Hop de KillerKingSolo, sing-box de SagerNet, FastNodes de rtwo2); no se permiten versiones modificadas ni el uso comercial. Consulta [LICENSE](../../../LICENSE).
- **Arreglar un nodo dice lo que hace.** Haz clic derecho en un nodo, o usa la sección Nodos:
  - **Arreglar: probar nodos en línea**: prueba los nodos más rápidos de la lista en línea y pone el mejor.
  - **Arreglar: nodos que funcionaron antes** (nuevo): prueba de nuevo la bóveda y pone el mejor. Útil cuando la lista en línea no está accesible.
  - **Arreglar: cambio rápido, sin probar**: pone el nodo que responde más rápido solo en las configuraciones, sin prueba ni reinicio.

  Sustituyen a "Sustituir seleccionado · solo configuraciones / probado".
- **Tamaño de la ventana:** la ventana se abre con altura suficiente para toda la barra lateral, así que el botón Ajustes ya no queda cortado (nunca más alta que la pantalla).
- **Últimas 24 horas:** Rescate ahora es morado, así que ya no se parece a PIA caída (rojo). La leyenda va con mayúscula.

## 1.1.0 (2026-10-28)

**Por qué actualizar:** todo lo que guarda Reality Hop está ahora en una carpeta que solo tú puedes abrir, una línea rota en la lista pública de nodos ya no puede detener todos los escaneos, y se corrigen varios fallos e instrucciones erróneas.

- **Una carpeta para todo.** Los ajustes, las configuraciones, la bóveda de nodos, los registros y el motor del túnel (`rh-core.exe`) están ahora en la carpeta de instalación con `RealityHop.exe` (`C:\Program Files\RealityHop` por defecto), no en `%LOCALAPPDATA%\RealityHop`. La configuración puede instalar en **otra carpeta** (paso Instalar → Cambiar...). Tras actualizar, la ventana ofrece una vez mover allí una instalación existente (un aviso de administrador; el túnel se detiene unos segundos y el inicio al arrancar sigue el cambio).
- **La carpeta de instalación es solo tuya.** Solo tu usuario de Windows, SYSTEM y los administradores pueden abrirla, porque contiene la clave SSH del router, las claves de los nodos y el secreto de la API. Antes, cualquier cuenta del PC podía leer Program Files.
- **Nombre:** Reality Hop, con un espacio, en todos los sitios donde lo ves: la ventana, la bandeja, el menú Inicio, la búsqueda de Windows y Aplicaciones y características. Los accesos directos del menú Inicio, del escritorio y de inicio de sesión cambian de nombre igual. El Administrador de tareas también muestra el nombre. Los nombres de archivos y carpetas siguen siendo `RealityHop` (`RealityHop.exe`, la carpeta de instalación, el repositorio de GitHub).
- **Solo router (nuevo):** la pregunta del router en la configuración tiene una tercera respuesta, **Solo router**, también en Ajustes. Entonces nada funciona en la conexión de este PC: el router pasa por el túnel los dispositivos que marcas o, con el nuevo interruptor **Todos los dispositivos de la red principal** (configuración y Router → Dispositivos), todos los de la Wi-Fi y la LAN principales del router, incluido este PC. Las redes de invitados e IoT se quedan como están. En este modo las pruebas de nodos se hacen en el router, porque el propio tráfico de este PC puede ir por el túnel, y se rechaza el IPv6 de la red principal para que nada esquive el túnel.
- **Versión de sing-box en la ventana:** debajo del nombre, por ejemplo `sing-box 1.13.2 · stable` o `sing-box 1.15.0-alpha.13 · test build`.
- **Corrección de seguridad del router:** sing-box en el router escuchaba el tráfico desviado en todas las direcciones, así que cualquier dispositivo de tu red podía conectarse al puerto 7895 del router y hacer que sing-box se llamara a sí mismo. La regla del cortafuegos del router ahora descarta todo paquete enviado directamente a ese puerto (el tráfico desviado conserva su puerto real). Pulsa **Enviar al router** una vez tras actualizar para instalarla.
- **Iconos de la barra lateral:** Nodos (globo), Túnel del PC (ordenador), Router (router) y Ayuda (signo de interrogación) usan la fuente de iconos de Windows en vez de un rombo, un cuadrado, un triángulo y un punto.
- **Barras de desplazamiento:** el control se pone del todo rojo bajo el puntero, sin las líneas grises de agarre en el centro.
- **Router → Dispositivos y la configuración:** los pasos para reservar una dirección eran erróneos. Es panel web de GL.iNet → **CLIENTS**, y luego el control **Reserved IP** junto al dispositivo.
- **Corregido:** una línea mal formada en la lista de nodos (un puerto como 99999) detenía todos los escaneos, sustituciones y rescates.
- **Corregido:** una ubicación de nodo con letras fuera de las de Europa occidental (como Łódź) detenía una sustitución a medias, con las configuraciones escritas pero sin desplegar.
- **Corregido:** poner un candidato en vless-5 o vless-6 fallaba cuando había menos de 6 nodos en uso.
- **Corregido:** Instalar de nuevo (reparar) en Ejecutar la configuración de nuevo podía romper la instalación al copiar el programa sobre sí mismo.
- **Corregido:** abrir Reality Hop cuando ya estaba abierto iniciaba una segunda ventana; ahora trae al frente la abierta.
- **Corregido:** un nombre de cuenta o carpeta con apóstrofo (como O'Brien) rompía la instalación, el inicio al arrancar y los accesos directos. En el paso de instalación que se ejecuta como administrador, un nombre así podía incluso ejecutarse como comando.
- **Corregido:** un carácter no ASCII o `%` en el nombre de usuario rompía Añadir clave al router.
- **Tratamiento más seguro de la lista de nodos:** se ignoran los nodos que apuntan a este PC o a la red local, y las huellas TLS desconocidas pasan a chrome.
- **Ajustes más seguros:** los números fuera de rango (como una comprobación cada 0 minutos) se limitan, y los ajustes, las configuraciones y la bóveda se escriben de forma atómica, así que la ventana y el vigilante nunca leen un archivo a medio escribir.
- **API de control:** ninguna página web puede llamar ya a la API local del túnel del PC (siempre necesitó el secreto). Se aplica desde el próximo reinicio del túnel.
- **Dispositivos del router:** solo se aceptan direcciones de una red local (nada de 999.1.1.1). Guardar y enviar espera a una acción en curso en vez de fallar en silencio.
- **Informar de un problema** ahora también sustituye los sitios web del registro de sing-box (host-N), su diferencia horaria y las direcciones MAC escritas como aabb.ccdd.eeff.
- README: un gráfico **Star History** y capturas de la ventana Dispositivos y de Ajustes.

## 1.0.4 (2026-10-27)

**Por qué actualizar:** el icono de la bandeja ahora se ve en la barra de tareas en vez de esconderse, y puedes cambiar qué dispositivos usan el túnel del router sin repetir la configuración.

- **Icono de la bandeja visible:** Windows 11 esconde cada icono nuevo de la bandeja tras la flecha `^`, y mover Reality Hop a Program Files en 1.0.2 contó como nuevo, así que el icono parecía faltar. Reality Hop ahora muestra su icono en la barra de tareas la primera vez que se ejecuta. Si lo escondes tú después (Configuración de Windows → Personalización → Barra de tareas → Otros iconos de la bandeja del sistema), se respeta tu elección.

- **Router → Dispositivos** (ventana nueva): todos los dispositivos que conoce el router, con los del túnel marcados. Marca para añadir, desmarca para quitar, o escribe una dirección. **Guardar y enviar** manda la lista al router.
- La misma ventana explica cómo mantener un dispositivo en una dirección, que es por lo que se guía el router. Desactiva en el teléfono la dirección MAC Wi-Fi cambiante ("privada" o "aleatoria") para tu red y luego reserva su dirección en el panel de GL.iNet (CLIENTS, el control Reserved IP junto al dispositivo). Un enlace abre el panel.
- README: una imagen más clara de cómo fluye el tráfico, y capturas de la aplicación.

## 1.0.3 (2026-10-27)

**Por qué actualizar:** Reality Hop es más fácil de encontrar, y ahora dice claramente de dónde vienen sus nodos.

- **Menú Inicio y búsqueda de Windows:** una opción en la configuración (paso Instalar) y en Ajustes, activada por defecto. Pulsa la tecla Windows y escribe Reality Hop. También hay un **icono de escritorio** opcional. Ambos siguen al programa cuando se mueve o se actualiza, y Desinstalar los quita.
- **De dónde vienen los nodos** ahora está enlazado en todos los sitios donde encuentras Reality Hop: la página de bienvenida de la configuración, Ajustes, el README y cada página de versión. Reality Hop toma sus nodos de la lista pública [rtwo2/FastNodes](https://github.com/rtwo2/FastNodes) y prueba cada uno antes de usarlo. El motor del túnel es [SagerNet/sing-box](https://github.com/SagerNet/sing-box).
- **Ajustes** enlaza a este registro de cambios ("Novedades") y a la página del proyecto.

## 1.0.2 (2026-10-27)

**Por qué actualizar:** pulsar **Actualizar** en 1.0.0 o 1.0.1 podía dejar Reality Hop medio roto hasta reiniciarlo: el icono de la ventana se convertía en la pluma predeterminada de Python, el recuadro del túnel del PC decía "Necesita reinicio", **Reiniciar túnel** informaba de que el túnel no volvió (aunque estaba en marcha) y Windows mostraba "Failed to remove temporary directory". Esta versión lo corrige y mueve Reality Hop a Program Files.

- **Corrección de la actualización:** RealityHop.exe es un programa de un solo archivo que se desempaqueta en una carpeta temporal al iniciarse. Cuando la versión antigua iniciaba la nueva, la nueva tomaba la carpeta temporal de la antigua en vez de desempaquetar la suya, y Windows eliminaba esa carpeta al cerrarse la antigua. Cada reinicio que hace el propio Reality Hop (tras una actualización, desde la bandeja, desde Ajustes) ahora da al nuevo proceso un inicio limpio.
- **Se instala en `C:\Program Files\RealityHop`** en vez de `%LOCALAPPDATA%\Programs\RealityHop`. La instalación pide un aviso UAC. También da a tu usuario de Windows derechos de modificación en esa única carpeta, así que las actualizaciones posteriores siguen instalándose en silencio. El programa nunca se ejecuta como administrador.
- **Paso desde 1.0.0 o 1.0.1:** la primera vez que abras la ventana tras esta actualización, Reality Hop ofrece moverse a Program Files (un aviso UAC). También actualiza la entrada del menú Inicio, el inicio de sesión y la lista de aplicaciones, y elimina la carpeta antigua. Se conservan tus ajustes, tus nodos y el túnel en marcha. Si la actualización a 1.0.2 llegó por el vigilante en segundo plano, reinicia Reality Hop una vez (bandeja → Salir, y ábrelo desde el menú Inicio) para que la versión corregida tome el relevo limpiamente.
- **Página de la versión:** la suma SHA-256 de `RealityHop.exe` ahora sale en las notas de la versión. Sustituye a la descarga aparte `RealityHop.exe.sha256`. GitHub también muestra la suma junto a la descarga, y el actualizador integrado la comprueba antes de instalar nada, así que actualizar funciona exactamente igual que antes.
- **Las notas de la versión** ahora vienen de este registro de cambios: qué cambió y por qué importa, en vez de una lista de commits.

## 1.0.1 (2026-10-27)

**Por qué actualizar:** si tu VPN no se conectaba a través de Reality Hop, esta es la causa probable. La configuración no decía qué protocolo de VPN usar.

- **Instrucciones de VPN:** el asistente de configuración, el README y la documentación ahora dicen que pongas tu VPN en **OpenVPN sobre TCP, puerto 443**. La VPN llega a Reality Hop por un proxy SOCKS5, y un proxy SOCKS5 solo lleva TCP, así que las conexiones UDP y WireGuard no pueden pasar. El puerto 443 es el puerto HTTPS normal, el que menos probablemente se bloquea.
- **Comprobar PIA** (asistente de configuración, paso VPN) ahora comprueba los cuatro ajustes de PIA: protocolo OpenVPN, transporte TCP, puerto remoto 443 y el proxy SOCKS5 en 127.0.0.1:2080. Te dice cuál está mal en vez de comprobar solo el proxy.
- **Archivos de configuración de OpenVPN:** el ejemplo ahora muestra las tres líneas que necesitas: `proto tcp`, `remote <server> 443`, `socks-proxy 127.0.0.1 2080`.

## 1.0.0 (2026-10-27)

Primera versión pública.

**Configuración**
- Un solo archivo: descarga `RealityHop.exe`, ejecútalo y el asistente lo instala en `%LOCALAPPDATA%\Programs\RealityHop` (pasó a Program Files en 1.0.2). No hacen falta derechos de administrador, salvo un aviso UAC si quieres que el túnel arranque con el PC.
- El asistente descarga sing-box (versiones oficiales, suma comprobada), busca y prueba los primeros 6 nodos de la lista pública [rtwo2/FastNodes](https://github.com/rtwo2/FastNodes), arranca el túnel y muestra cómo configurar tu aplicación VPN.
- Elige sing-box **estable** (por defecto) o **versiones de prueba** (beta, alfa).

**Mantener la conexión**
- El vigilante en segundo plano (icono de la bandeja) comprueba cada nodo por el túnel activo cada 60 minutos. Un nodo muerto se vuelve a comprobar dos veces antes de sustituirlo, así que una prueba perdida no te cuesta un nodo que funciona.
- Cuando todos los nodos están muertos, **Rescate** repone desde la bóveda, una lista de nodos que funcionaron antes. Funciona incluso cuando no se puede descargar la lista pública de nodos.
- Con PIA, Reality Hop sigue el propio estado de conexión de PIA y repara al momento cuando PIA no puede reconectarse.
- Al iniciar sesión el icono de la bandeja muestra al momento el último estado conocido y comprueba en cuanto el túnel responde, en vez de quedarse en gris.
- **Detener / Iniciar** apaga todo para cuando estás fuera, incluido el inicio al arrancar.

**Router (opcional, GL.iNet)**
- Pasa un teléfono, una consola o una TV por el túnel sin instalar nada en ellos. El asistente te guía paso a paso: clave SSH, sing-box en el router, elegir dispositivos. La contraseña de tu router se escribe en el propio `ssh` de Windows; Reality Hop nunca la ve.
- El router se repara solo desde la bóveda mientras tu PC está apagado.
- Desactiva las funciones de router y la sección del router desaparece.

**Actualizaciones**
- Reality Hop se actualiza desde GitHub Releases y comprueba la suma antes de sustituir el programa.
- sing-box se actualiza solo a diario en tu canal, aparte de las versiones de Reality Hop.

**Ver e informar**
- **Mostrar archivos del backend** añade botones para las carpetas `PC`, `Router` y `logs`: las configuraciones activas, los scripts del router y los tres registros.
- **Informar de un problema** hace una copia anónima de los registros, con direcciones, nombres, claves y secretos sustituidos por marcas, lista para adjuntar a un issue de GitHub. Nada se envía automáticamente.

**Licencia:** PolyForm Noncommercial 1.0.0. Libre para usar, modificar y compartir; no para venta ni uso comercial.
