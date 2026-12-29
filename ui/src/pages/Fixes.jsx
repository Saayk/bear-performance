// Bear Performance — by Bear Client · developed by Saayk · MIT License
// One-click repairs with Windows' own tools.
import { call } from '../api.js'
import { Icon, PageHead, Spinner, pick, useAction, useApp, useCommand, useT, useToast } from '../ui.jsx'

export default function Fixes() {
  const t = useT()
  const toast = useToast()
  const { prefs, navigate } = useApp()
  const list = useCommand('fixes_list').data ?? []
  const [busy, run] = useAction()

  const fix = (f) => run(f.id, async () => {
    const r = await call('run_fix', { id: f.id })
    if (r === 'done') toast(t(`${f.es[0]}: hecho.`, `${f.en[0]}: done.`), 'ok')
    if (r === 'opened') toast(t('Se abrió una ventana de Windows que sigue sola. Puedes seguir usando el PC.', 'A Windows window opened and carries on by itself. You can keep using the PC.'), 'info')
  })
  return (
    <div className="page">
      <PageHead />
      <div className="gridc">
        {list.map((f) => {
          const [title, what, when, meanwhile] = pick(prefs.language, [f.es, f.en])
          return (
            <div className="card cfg" key={f.id}>
              <h3><Icon name={f.icon} />{title}</h3>
              <p className="sub">{what}</p>
              <p className="sub"><b>{t('Para cuando:', 'For when:')}</b> {when}</p>
              {meanwhile && <p className="muted small">{meanwhile}</p>}
              <div className="row"><button className="btn" disabled={!!busy} onClick={() => fix(f)}>{busy === f.id ? <Spinner /> : <Icon name="fixes" />}{busy === f.id ? t('Arreglando…', 'Repairing…') : t('Arreglar', 'Repair')}</button></div>
            </div>
          )
        })}
        <div className="card cfg">
          <h3><Icon name="wifi" />{t('Internet', 'Internet')}</h3>
          <p className="sub">{t('Deshace lo que se cambió en tu red y vacía la caché de DNS.', 'Undoes what was changed in your network and clears the DNS cache.')}</p>
          <p className="sub"><b>{t('Para cuando:', 'For when:')}</b> {t('No cargan las webs o la conexión va rara.', 'Sites do not load or the connection acts up.')}</p>
          <div className="row"><button className="btn" onClick={() => navigate('network')}><Icon name="arrow" />{t('Ir a Internet', 'Go to Internet')}</button></div>
        </div>
      </div>
    </div>
  )
}
