// Bear Performance — by Bear Client · developed by Saayk · MIT License
// Everything that is useful now and then, out of the way of the main sections.
import { Icon, PageHead, useApp, useT } from '../ui.jsx'

const TOOLS = [
  ['fps', 'Medir FPS', 'Measure FPS', 'Compara un juego con y sin Game Boost.', 'Compare a game with and without Game Boost.'],
  ['crosshair', 'Mira', 'Crosshair', 'Una mira en el centro de la pantalla.', 'A crosshair in the centre of the screen.'],
  ['cleaner', 'Limpieza', 'Cleanup', 'Borra temporales y cachés.', 'Delete temporary files and caches.'],
  ['startup', 'Programas al arrancar', 'Startup programs', 'Elige qué se abre con Windows.', 'Choose what opens with Windows.'],
  ['processes', 'Procesos', 'Processes', 'Qué está usando la CPU y la RAM.', 'What is using the CPU and RAM.'],
  ['memory', 'Memoria', 'Memory', 'Cómo está repartida tu RAM.', 'How your RAM is being used.'],
  ['system', 'Mi PC', 'My PC', 'Hardware, controladores e informe.', 'Hardware, drivers and report.']
]

export default function Tools() {
  const t = useT()
  const { navigate } = useApp()
  return (
    <div className="page">
      <PageHead title={t('Herramientas', 'Tools')} />
      <div className="grid three tools">
        {TOOLS.map(([id, es, en, des, den]) => (
          <button className="card tool" key={id} onClick={() => navigate(id)}>
            <Icon name={id} />
            <strong>{t(es, en)}</strong>
            <span>{t(des, den)}</span>
          </button>
        ))}
      </div>
    </div>
  )
}
