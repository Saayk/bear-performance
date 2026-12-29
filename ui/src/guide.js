// Bear Performance — by Bear Client · developed by Saayk · MIT License
// What every tab does, what it is for and what it costs. The sidebar, the head of each page and the
// "What everything does" page all read from here, so a tab cannot exist without its explanation.

/** [id, [es, en] name, [es, en] what it does, [es, en] what it is for, [es, en] what to keep in mind] */
const PAGES = {
  overview: [['Inicio', 'Home'],
    ['Te dice qué pieza de tu PC frena tus juegos y qué te falta por activar.', 'Tells you which part of your PC holds your games back and what is left to turn on.'],
    ['Para saber qué tocar primero en vez de probar a ciegas.', 'To know what to change first instead of guessing.'],
    ['El freno se calcula con una medición real: hazla una vez en Medir FPS.', 'What holds you back comes from a real measurement: take one in Measure FPS.']],
  galactic: [['Modo Galáctico', 'Galactic Mode'],
    ['Un solo botón ajusta a la vez los gráficos del juego, la tarjeta gráfica, el procesador y Windows.', 'One button tunes the game\'s graphics, the graphics card, the processor and Windows at once.'],
    ['Para sacar todos los FPS que tu PC puede dar sin tocar nada a mano.', 'To get every FPS your PC can give without changing anything by hand.'],
    ['Cuanto más alto el nivel, más simple se ve el juego. El botón Desactivar lo deja todo como estaba.', 'The higher the level, the simpler the game looks. The Turn off button puts everything back.']],

  gaming: [['Juegos', 'Games'],
    ['Lista tus juegos, los abre y enciende Game Boost mientras juegas.', 'Lists your games, opens them and turns Game Boost on while you play.'],
    ['Para que el juego vaya primero y lo demás espere: prioridad de CPU, servicios en pausa y apps cerradas.', 'So the game comes first and everything else waits: CPU priority, paused services and closed apps.'],
    ['Al cerrar el juego todo vuelve a la normalidad. Bear Performance tiene que estar abierto.', 'When the game closes everything returns to normal. Bear Performance has to be running.']],
  gamesettings: [['Gráficos del juego', 'Game graphics'],
    ['Cambia los gráficos dentro del propio juego: sombras, distancia, efectos y resolución.', 'Changes the graphics inside the game itself: shadows, distance, effects and resolution.'],
    ['Es lo que más FPS da en un PC flojo: la gráfica dibuja menos cosas en cada fotograma.', 'It gives the most FPS on a weak PC: the card draws fewer things in every frame.'],
    ['El juego se ve más simple y tiene que estar cerrado. Antes se guarda una copia de su archivo.', 'The game looks simpler and must be closed. A copy of its file is saved first.']],
  fps: [['Medir FPS', 'Measure FPS'],
    ['Cuenta los fotogramas de tu juego sin meterse dentro de él.', 'Counts your game\'s frames without getting inside it.'],
    ['Para comprobar con números si un cambio te da más FPS o no.', 'To check with numbers whether a change gives you more FPS or not.'],
    ['Mide siempre en la misma zona del juego: si cambias de sitio, la comparación no vale.', 'Always measure in the same spot of the game: moving elsewhere makes the comparison useless.']],
  crosshair: [['Mira', 'Crosshair'],
    ['Dibuja una mira en el centro exacto de la pantalla, encima del juego.', 'Draws a crosshair in the exact centre of the screen, above the game.'],
    ['Para apuntar en juegos que no la tienen o cuya mira se ve mal.', 'To aim in games that have none or where it is hard to see.'],
    ['No toca el juego. Funciona en ventana o en pantalla completa sin bordes.', 'It does not touch the game. Works in windowed or borderless full screen.']],

  gpu: [['Tarjeta gráfica', 'Graphics card'],
    ['Ajusta la velocidad, la memoria y el consumo de tu gráfica, y las opciones de Windows que la afectan.', 'Adjusts your card\'s speed, memory and power, and the Windows options that affect it.'],
    ['Para dar más FPS cuando la gráfica es lo que te frena, o para que haga menos ruido y calor.', 'For more FPS when the card is what holds you back, or less noise and heat.'],
    ['Subir la velocidad sirve solo en NVIDIA. Cada prueba se deshace sola a los 20 segundos si no la confirmas.', 'Raising the speed works only on NVIDIA. Every test undoes itself after 20 seconds unless you confirm it.']],
  cpu: [['Procesador', 'Processor'],
    ['Decide cuánto se apura el procesador en subir de velocidad y cuánta energía gasta.', 'Decides how eagerly the processor speeds up and how much power it uses.'],
    ['Para quitar tirones cuando el procesador se duerme entre fotogramas, o para que un portátil no se caliente.', 'To remove stutter when the processor dozes off between frames, or keep a laptop cool.'],
    ['Más velocidad es más calor y ventilador. No sube el voltaje ni salta los límites del fabricante.', 'More speed means more heat and fan noise. It does not raise voltage or go past the maker\'s limits.']],
  bios: [['BIOS', 'BIOS'],
    ['Revisa lo que tu placa tiene apagado y te lleva a la BIOS con los pasos para tu marca.', 'Checks what your motherboard has turned off and takes you to the BIOS with the steps for your brand.'],
    ['Para que la RAM vaya a la velocidad que pagaste y la gráfica use toda su memoria a la vez.', 'So your RAM runs at the speed you paid for and the card uses all its memory at once.'],
    ['Windows no deja cambiar la BIOS desde una app en un PC normal: aquí se revisa y se te guía; el cambio lo haces tú.', 'Windows does not let an app change the BIOS of a normal PC: this checks and guides you; you make the change.']],
  memory: [['Memoria RAM', 'RAM'],
    ['Muestra en qué se va tu RAM y puede vaciar la que Windows guarda «por si acaso».', 'Shows where your RAM goes and can empty what Windows keeps "just in case".'],
    ['Para saber si te falta memoria o si hay algo que la está llenando.', 'To know whether you are short of memory or something is filling it.'],
    ['Tener poca RAM «libre» es normal: la que está «en espera» se libera en cuanto un juego la pide.', 'Having little "free" RAM is normal: "standby" memory is freed as soon as a game asks.']],
  optimize: [['Ajustes de Windows', 'Windows settings'],
    ['Todos los ajustes de Windows, uno a uno y con su explicación.', 'Every Windows setting, one by one and explained.'],
    ['Para elegir tú exactamente qué cambiar.', 'To choose exactly what to change yourself.'],
    ['Los marcados como avanzados ayudan en unos PC y molestan en otros.', 'The ones marked advanced help some PCs and get in the way on others.']],
  network: [['Internet', 'Internet'],
    ['Mide tu conexión, busca el DNS más rápido y repara la red.', 'Measures your connection, finds the fastest DNS and repairs the network.'],
    ['Para saber si el lag viene de tu casa y para que webs y launchers abran antes.', 'To know whether lag comes from your home, and to open sites and launchers sooner.'],
    ['Ningún programa puede bajar el ping que depende de tu operadora o del servidor del juego.', 'No program can lower the ping that depends on your provider or on the game\'s server.']],

  profiles: [['Perfiles', 'Profiles'],
    ['Grupos de ajustes ya pensados para un tipo de PC o para un juego concreto.', 'Groups of settings made for one kind of PC or one game.'],
    ['Para acertar en dos clics: PC humilde, portátil, competitivo, streaming, tu juego…', 'To get it right in two clicks: low-end PC, laptop, competitive, streaming, your game…'],
    ['Cada perfil enseña todo lo que hace antes de aplicarlo y se puede deshacer.', 'Each profile shows everything it does before applying and can be undone.']],
  community: [['Comunidad', 'Community'],
    ['Configuraciones de otra gente en forma de código: copias uno y se aplica en tu PC, o compartes el tuyo.', 'Other people\'s configurations as a code: copy one and apply it to your PC, or share yours.'],
    ['Para aprovechar lo que ya le funciona a alguien con un PC como el tuyo.', 'To use what already works for someone with a PC like yours.'],
    ['Todo es público en GitHub y sin cuentas aquí. Un código nunca puede aplicar ajustes delicados.', 'Everything is public on GitHub, with no accounts here. A code can never apply sensitive settings.']],

  cleaner: [['Limpieza', 'Cleanup'],
    ['Borra archivos temporales, cachés y restos que ya no hacen falta.', 'Deletes temporary files, caches and leftovers no longer needed.'],
    ['Para recuperar espacio: con el disco casi lleno, Windows y los juegos van más lentos.', 'To recover space: with a nearly full drive, Windows and games slow down.'],
    ['No toca tus documentos ni contraseñas. Lo borrado no se recupera.', 'It does not touch your documents or passwords. What is deleted cannot be recovered.']],
  startup: [['Al encender', 'At startup'],
    ['Enseña los programas que se abren solos con Windows y te deja apagarlos.', 'Shows the programs that open with Windows and lets you turn them off.'],
    ['Para que el PC encienda antes y te quede más RAM libre para jugar.', 'So the PC starts sooner and more RAM is left for games.'],
    ['Apagar uno no lo desinstala: lo sigues abriendo cuando quieras.', 'Turning one off does not uninstall it: you can still open it any time.']],
  processes: [['Procesos', 'Processes'],
    ['Lista lo que está abierto ahora mismo, ordenado por lo que gasta.', 'Lists what is running right now, sorted by what it uses.'],
    ['Para encontrar al culpable cuando el PC va lento de repente.', 'To find the culprit when the PC suddenly slows down.'],
    ['Solo mira: no cierra nada.', 'It only looks: it closes nothing.']],
  apps: [['Apps de fábrica', 'Built-in apps'],
    ['Quita las apps que venían con Windows y no usas.', 'Removes the apps that came with Windows and you do not use.'],
    ['Para tener menos cosas en segundo plano y más espacio.', 'To have fewer things in the background and more space.'],
    ['Se pueden volver a instalar desde aquí. Nunca se ofrecen piezas que Windows necesita.', 'They can be installed again from here. Parts Windows needs are never offered.']],
  fixes: [['Arreglos', 'Repairs'],
    ['Reparaciones de un clic: sonido, Bluetooth, tienda, actualizaciones, archivos de Windows…', 'One-click repairs: sound, Bluetooth, store, updates, Windows files…'],
    ['Para arreglar lo típico que se rompe en Windows sin formatear.', 'To fix the usual things that break in Windows without reinstalling.'],
    ['Usa solo las herramientas del propio Windows. Algunas tardan varios minutos.', 'It only uses Windows\' own tools. Some take several minutes.']],
  system: [['Mi PC', 'My PC'],
    ['Las piezas de tu PC, sus controladores y si algún dispositivo falla.', 'Your PC\'s parts, its drivers and whether any device is failing.'],
    ['Para saber qué tienes o para pasar un informe a quien te ayude.', 'To know what you have or to give a report to someone helping you.'],
    ['Los datos no salen de tu PC salvo que tú los copies.', 'The data does not leave your PC unless you copy it.']],

  guide: [['Qué hace cada cosa', 'What everything does'],
    ['Un buscador con la explicación de cada pestaña, cada ajuste y cada palabra rara.', 'A search over the explanation of every tab, every setting and every odd word.'],
    ['Para entender algo antes de tocarlo.', 'To understand something before touching it.'],
    null],
  restore: [['Restaurar', 'Restore'],
    ['Lista todo lo que Bear Performance ha cambiado y lo devuelve a su valor anterior.', 'Lists everything Bear Performance has changed and puts back its previous value.'],
    ['Para deshacer una sola cosa, o todo, si algo no te gusta.', 'To undo one thing, or everything, if you do not like something.'],
    ['Lo borrado en Limpieza no vuelve, y las apps quitadas se reinstalan desde Apps de fábrica.', 'Files deleted in Cleanup do not come back, and removed apps are reinstalled from Built-in apps.']],
  settings: [['Ajustes', 'Settings'],
    ['Idioma, inicio con Windows, avisos, aspecto y actualizaciones de Bear Performance.', 'Language, start with Windows, alerts, looks and updates of Bear Performance.'],
    ['Para que la app se comporte como a ti te gusta.', 'To make the app behave the way you like.'],
    null]
}

/** The sidebar: each group with its icon and tabs; the first ones have no group and are always in sight. */
export const NAV = [
  [null, null, ['overview', 'galactic']],
  [['Jugar', 'Play'], 'gamepad', ['gaming', 'gamesettings', 'fps', 'crosshair']],
  [['Tu PC', 'Your PC'], 'system', ['gpu', 'cpu', 'bios', 'memory', 'optimize', 'network']],
  [['Configuraciones', 'Configurations'], 'profiles', ['profiles', 'community']],
  [['Mantenimiento', 'Maintenance'], 'fixes', ['cleaner', 'startup', 'processes', 'apps', 'fixes', 'system']],
  [['Ayuda', 'Help'], 'guide', ['guide', 'restore']]
]

export const page = (id) => {
  const [name, does, why, note] = PAGES[id]
  return { id, name, does, why, note }
}

export const ALL = [...NAV.flatMap(([, , ids]) => ids), 'settings']

/** Words that show up around the app. */
export const WORDS = [
  [['FPS', 'FPS'], ['Fotogramas por segundo: cuántas imágenes dibuja tu PC cada segundo. Más FPS, más fluido.', 'Frames per second: how many pictures your PC draws each second. More FPS, smoother.']],
  [['1% mínimos', '1% lows'], ['Los FPS en los peores momentos. Si la media es alta pero este número es bajo, notas tirones.', 'The FPS in the worst moments. If the average is high but this is low, you feel stutter.']],
  [['Cuello de botella', 'Bottleneck'], ['La pieza que va al máximo mientras las demás esperan. Es la única que merece la pena aliviar.', 'The part running flat out while the others wait. It is the only one worth relieving.']],
  [['Input lag', 'Input lag'], ['El tiempo entre que mueves el ratón y lo ves en pantalla.', 'The time between moving the mouse and seeing it on screen.']],
  [['Ping', 'Ping'], ['Lo que tarda un mensaje en ir al servidor del juego y volver.', 'How long a message takes to reach the game server and come back.']],
  [['Jitter', 'Jitter'], ['Cuánto cambia el ping de un momento a otro. Si es alto, el juego va a saltos aunque el ping sea bajo.', 'How much ping changes from one moment to the next. If high, the game jumps even with low ping.']],
  [['DNS', 'DNS'], ['La guía que traduce el nombre de una web a su dirección. Uno rápido abre antes las páginas; no cambia el ping.', 'The directory that turns a site\'s name into its address. A fast one opens pages sooner; it does not change ping.']],
  [['XMP / EXPO', 'XMP / EXPO'], ['El perfil de fábrica que hace que tu RAM vaya a la velocidad que pone en la caja. Suele venir apagado.', 'The factory profile that makes your RAM run at the speed on the box. It usually comes turned off.']],
  [['Doble canal', 'Dual channel'], ['Dos módulos de RAM trabajando a la vez. Con gráfica integrada puede ser la mejora más grande que existe.', 'Two RAM sticks working together. With integrated graphics it can be the biggest upgrade there is.']],
  [['Resizable BAR', 'Resizable BAR'], ['Deja que el procesador vea toda la memoria de la gráfica de una vez. En algunos juegos da FPS.', 'Lets the processor see all of the card\'s memory at once. It gives FPS in some games.']],
  [['Overclock', 'Overclock'], ['Hacer que una pieza vaya más rápido que de fábrica. Da FPS a cambio de calor y, si te pasas, cuelgues.', 'Running a part faster than from the factory. Gives FPS in exchange for heat and, if you overdo it, crashes.']],
  [['Límite de energía', 'Power limit'], ['Los vatios que la gráfica puede gastar. Bajarlo la enfría; pierde algo de velocidad.', 'The watts the card may use. Lowering it cools the card; it loses a little speed.']],
  [['Shaders', 'Shaders'], ['Pequeños programas que pintan luces y materiales. Si se borra su caché, el juego da tirones hasta rehacerla.', 'Small programs that paint light and materials. If their cache is deleted, the game stutters until it is rebuilt.']],
  [['Anti-cheat', 'Anti-cheat'], ['El programa que vigila las trampas en juegos online. Bear Performance no lo toca ni se mete en los juegos.', 'The program that watches for cheating in online games. Bear Performance does not touch it or get inside games.']],
  [['Punto de restauración', 'Restore point'], ['Una foto de la configuración de Windows para volver atrás si algo sale mal.', 'A snapshot of Windows\' configuration to go back to if something goes wrong.']],
  [['Código BEAR2', 'BEAR2 code'], ['Una configuración entera escrita en una línea. Solo guarda qué ajustes están activos: ningún dato tuyo.', 'A whole configuration written in one line. It only holds which settings are on: none of your data.']]
]
