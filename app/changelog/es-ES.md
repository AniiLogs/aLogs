# aLogs — notas del parche (Español)

## 0.1.40

### Novedades
- **aLogs en tu idioma:** la app, todo lo que muestra sobre el juego, los mapas y avisos de Sanctum Helper, la bandeja del sistema, las ventanas de actualización, el instalador y estas notas del parche, en los 13 idiomas del juego. **Usar el idioma del juego** (Ajustes generales › General, activado por defecto) sigue el idioma que elegiste en Aniimo y cambia con él cuando lo cambias allí. Desactívalo para elegir tú un idioma; con la sesión iniciada, ese es el idioma de tu cuenta de AniiLogs, el mismo que el de la web, así que cambiarlo en uno de los dos lo cambia en ambos. Los nombres propios del juego usan los términos del juego en ese idioma.
- **Las pantallas del juego se leen en todos los idiomas:** con Aniimo en cualquiera de sus 13 idiomas, aLogs ahora lee sus pantallas (barra del jefe, pantallas de resultados, Datos de batalla, Holosimulador de batalla, Robo de huevos, tu Perfil) en ese idioma, con las propias palabras del juego, así que tus partidas se registran y se envían juegues en el idioma que juegues. Nada que instalar: cuando Windows no tiene reconocimiento de texto para el idioma (tailandés, o chino, japonés, coreano y ruso sin su OCR de Windows), aLogs lo lee con su propio lector de texto integrado. Los nombres de los jugadores también se leen en caracteres chinos, japoneses y tailandeses.
- **Cuando el juego se ejecuta como administrador,** el Panel y la página de Sanctum Helper lo indican: Windows no deja entonces que la tecla de mantener y el botón del mando de Sanctum Helper ni las pulsaciones automáticas de aLogs lleguen al juego. Inicia el juego de forma normal o pulsa **Dejar que aLogs llegue al juego**: tras un aviso de administrador de Windows, el medidor y Sanctum Helper se ejecutan como administrador hasta que se cierra el juego (la ventana de aLogs nunca).
- **Ajustes generales › Cuenta:** tu cuenta de AniiLogs en un solo lugar: iniciar y cerrar sesión, tu personaje vinculado, quién puede ver tu perfil (Público, Personalizado o Privado), el nombre con el que te muestra la web, quién puede ver Mis partidas, si te encuentran por tu nombre visible o en buscadores, y Mostrar mi estado en línea. Se guardan con tu cuenta, así que Editar perfil en la web y aLogs siempre coinciden. (Antes estaban en Clasificaciones › Cuenta y solo en la web.)
- **Beta Menu › Formulas** (testers): las comprobaciones de la guía de fórmulas que aún hay que probar en el juego, una tarjeta por cada una: qué habilidad de qué Aniimo causa el efecto, qué probar, y una casilla de respuesta y otra de comentario. Las respuestas de todos aparecen al momento, así ves qué queda por probar.
- **Plug-ins hechos por otras personas:** aLogs ya puede instalar plug-ins creados fuera de aLogs, una vez que AniiLogs los ha revisado y firmado. Cada uno tiene su propio sitio en la barra lateral, con su interruptor y su página, y cuando sale una versión aprobada más nueva aparece **Actualización disponible** bajo su nombre: un clic la instala, sin reiniciar aLogs. Ajustes generales › Plug-ins los muestra. Sanctum Helper es el primero: sus actualizaciones, incluidos los nuevos mapas de Sanctum, ya pueden llegar por su cuenta, entre actualizaciones de aLogs.
- **Modo de desarrollador, para quienes crean plug-ins:** inicia aLogs con `--dev-plugins` para ejecutar también tu propio plug-in sin firmar desde `%LOCALAPPDATA%\aLogs\plugins-dev`. Un aviso indica que está activado, y no se envía nada a las clasificaciones hasta que aLogs vuelva a iniciarse con normalidad.
- **Sanctum Helper se actualiza por su cuenta:** ahora llega desde sus propias versiones (github.com/AniiLogs/SanctumHelper) y está en la carpeta de plug-ins de aLogs, como todos. Cuando AniiLogs aprueba una versión nueva, aparece **Actualización disponible** bajo su nombre.
- **El modo de desarrollador añade Ajustes generales › Plug-ins:** con `--dev-plugins`, abre la carpeta de plug-ins y desactiva por completo cualquier plug-in (sin sitio en la barra lateral, nada sobre el juego) hasta que lo vuelvas a activar.
- **Instala tú mismo los plug-ins aprobados:** Ajustes generales › Plug-ins muestra los plug-ins que AniiLogs ha aprobado. **Instalar** añade uno con un clic; tiene su propio sitio en la barra lateral y se actualiza igual. (El modo de desarrollador sigue añadiendo la carpeta de plug-ins y los interruptores que desactivan un plug-in por completo.)
- **Los plug-ins aprobados se actualizan en cuanto sus creadores publican:** AniiLogs aprueba un plug-in una vez, y cada nueva versión en su propio repositorio muestra **Actualización disponible** bajo su nombre, comprobada con la huella del archivo que da GitHub. Una versión que AniiLogs retire deja de ejecutarse hasta la siguiente.
- **Las actualizaciones de plug-ins aparecen en unos 15 minutos:** aLogs las busca cada 15 minutos, también minimizado o en la bandeja, y cada vez que abres Ajustes generales › Plug-ins o la página de un plug-in.
- **La versión de cada plug-in de un vistazo:** aparece bajo su nombre en la barra lateral («v1.0.2»). Cuando hay una actualización, el aviso de actualización ocupa su lugar.
- **La versión de aLogs junto a su nombre en la barra lateral:** «v0.1.40», o con el número de beta en ámbar en una beta («v0.1.40 B14»).
- **Acerca de › Buscar actualizaciones también comprueba cada plug-in,** así la actualización de un plug-in aparece bajo su nombre a la vez que la de aLogs.
- **Aniimo Outings, un plug-in nuevo, viene con aLogs y está activado:** lee la pantalla de recompensas cuando tus Aniimo vuelven de una salida y envía lo que han traído a AniiLogs para las tablas de botín. No tiene sitio en la barra lateral: si no lo quieres, desactívalo en Ajustes generales › Plug-ins; se queda desactivado.

### Mejoras
- **Listo para la actualización de la Temporada 2 de Aniimo (10 dic.):** el medidor y las clasificaciones conocen los jefes nuevos y modificados, las semanas de Interlink llegan hasta el 18 de enero y Sanctum Helper tiene mapas de las nuevas distribuciones de Sanctum.
- **Un consejo para ver al instante los mapas de los Sanctum:** con Ajustes › Pantalla › Iluminación global precalculada desactivada en el juego, la página de Sanctum Helper sugiere activarla. El juego indica entonces qué Sanctum carga, y Sanctum Helper muestra su mapa al instante en lugar de esperar a reconocer tu minimapa.
- **Sanctum Helper distingue con más seguridad los Sanctum que se parecen:** cuando dos disposiciones se ven iguales en tu minimapa, compara las zonas en las que sus mapas difieren, y espera en vez de adivinar mientras dos sigan encajando con lo que has explorado.
- **Informar de un problema envía las líneas en las que el juego carga sus zonas,** de su propio registro, para comprobar un Sanctum mal identificado con lo que cargó el juego.
- **Recuperas los controles en cuanto aLogs ha capturado la pantalla:** en Robo de huevos, Interconexión y el Holosimulador de batalla, aLogs retiene tus controles solo hasta leer la pantalla y guardar sus capturas; el envío se hace en segundo plano. En la pantalla de rango de Robo de huevos vuelven tras 15 s como máximo, y la pantalla se sigue leyendo y enviando.
- **Todo lo que muestra aLogs está ahora en tu idioma,** también los mensajes del servidor de AniiLogs (inicio de sesión, fotos del perfil, Informar de un problema, la línea de las clasificaciones en el Panel), las etiquetas del mapa, la brújula y los nombres de teclas de Sanctum Helper, las descripciones de los complementos y la ventana de idioma del instalador.
- **Al día con la actualización del juego del 11 de dic. (build 4168523):** los jefes renombrados (Alpha Thunderstorm Turbo, Alpha Jartillary) y los nombres nuevos que añadió el juego se conocen en los 13 idiomas, así que el medidor y las clasificaciones los muestran como el juego.

### Correcciones
- **El explorador de distribuciones de Sanctum Helper muestra todas con el juego cerrado:** sin Aniimo abierto mostraba una imagen rota en cada una.
- **Servidor de Europa: Sanctum Helper ve tus partidas de Robo de huevos.** El servidor de Europa nombra sus servidores de juego de forma distinta a América y Asia-Pacífico, así que aLogs nunca sabía que estabas en una partida allí.
- **Vincular personaje funciona aunque aLogs se iniciara antes de que entraras en el juego,** y la app muestra cuándo se está leyendo tu Perfil.
- **Las partidas de Robo de huevos vuelven a enviar sus clips:** desde la actualización del juego del 11 de dic., algunos medidores no enviaban clips con una partida.
- **Plug-ins: «Comprobar ahora» se puede volver a pulsar después de la primera comprobación.**
- **Actualizar un plug-in mientras el juego se ejecuta como administrador ya no lo rompe hasta reiniciar** (Sanctum Helper perdía su mapa).
- **Holosimulador: abrir un cofre de recompensa junto a la puerta de salida ya no retiene tus entradas durante 8 segundos.**
- **Holosimulador: la pantalla de Gizmo vuelve a leer todos los gizmos desde la Temporada 2** (solo leía algunos).
- **Holosimulador: tu mando ya no llega al juego mientras aLogs lee la pantalla de Gizmo.**
- **Las partidas de Interlink vuelven a llevar su imagen de Alineación** (la pantalla de Alineación tiene un título nuevo desde la Temporada 2).
- **Holosimulador: un Gizmo de Núcleo mejorado (Final) vuelve a contar 3 elecciones,** así que se lee cada Gizmo.

## 0.1.39

### Novedades
- **Se cuentan los usos de las habilidades de tus Aniimo de apoyo:** aLogs cuenta cuántas veces usas las habilidades de núcleo de tus tres Aniimo de apoyo y tu Definitiva en un combate de Interconexión, y envía los recuentos con la partida.
- **Abrir carpeta de Player.log:** un botón en el Panel que abre la carpeta del registro propio del juego.
- **Tu ping, en Ajustes generales › Red:** aLogs mide tu ping al servidor del juego cada pocos segundos mientras la pestaña está abierta, y muestra cuánto tardó el juego en conectarse al servidor propio de cada zona (mundo compartido, tu propio mundo, mazmorras).
- **Tu ping en el juego (Red › Mostrar mi ping en el juego, activado por defecto):** abajo a la izquierda, dibujado igual que el juego dibuja tu UID abajo a la derecha. La pestaña Red también indica la región del servidor y los servidores a los que se hace ping.

### Mejoras
- **Las partidas del Holosimulador de batalla indican en qué forma estaba cada Aniimo,** leída de su tarjeta en la pantalla de Victoria.
- **Solo las partidas van a las clasificaciones de Interconexión:** tu mejor puntuación del menú del juego se queda en tu propio registro de puntuaciones, y solo se envía cuando la web cuenta las puntuaciones del menú para tu cuenta.
- **Más ligero para tu PC durante una partida de Robo de huevos:** mientras no hay ninguna pantalla abierta, aLogs mira la parte superior de la imagen del juego, donde aparecen la barra de un jefe y el título de la pantalla final, y lee ese título unas cuantas veces por segundo. Antes copiaba la ventana entera en cada vistazo y leía cada cuadro de texto cada vez. La pantalla final se sigue reteniendo en cuanto aparece, y luego se lee y se envía.
- **Sanctum Helper es más ligero para tu PC en una partida de Robo de huevos:** mira el minimapa 30 veces por segundo (antes 60) y dibuja su mapa hasta 30 veces por segundo (antes 60), y averiguar dónde estás lleva entre una cuarta parte y algo más de la mitad del tiempo que antes, según el mapa (sigue siendo unas 15 veces por segundo). La flecha, el cono de visión y el mapa se mueven en pasos de 1/30 s.
- **La opción de Rendimiento "Redibujar el mapa de esquina mientras te mueves" ya no existe:** no cambiaba nada, sus dos opciones dibujaban el mapa igual.
- **Robo de huevos: el Panel indica "extracción" en una partida de la que saliste,** la palabra del propio juego (antes decía "huida").

### Correcciones
- **La Oferta especial del líder se lee aunque se muevan los personajes que hay detrás de la pantalla de Alineación,** y se vuelve a leer después de que cambien los puestos.
- **Se lee el botín de Robo de huevos de un millón o más (hasta 999.999.999):** a un botín de siete cifras se le cortaba la última cifra, así que la partida se enviaba sin su botín y no aparecía en la clasificación de botín.
- **Holosimulador de batalla: el MVP nunca se queda fuera del equipo,** aunque otro Aniimo se le parezca mucho: la tarjeta de MVP se compara con la alineación de la pantalla de Detalles del entrenamiento.
