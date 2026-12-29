// Bear Performance — by Bear Client · developed by Saayk · MIT License
// The explanation of everything in one searchable place: tabs, optimizations and odd words.
import { useState } from 'react'
import { ALL, WORDS, page } from '../guide.js'
import { Effects, Icon, PageHead, pick, useApp, useCommand, useT } from '../ui.jsx'

const fold = (text) => text.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '')

export default function Guide() {
  const t = useT()
  const { prefs, navigate } = useApp()
  const say = (pair) => pick(prefs.language, pair)
  const { data } = useCommand('tweaks')
  const [query, setQuery] = useState('')
  const words = fold(query).split(/\s+/).filter(Boolean)
  const fits = (...texts) => { const all = fold(texts.join(' ')); return words.every((w) => all.includes(w)) }

  const tabs = ALL.map(page).filter((g) => fits(say(g.name), say(g.does), say(g.why), say(g.note)))
  const rows = (data?.tweaks ?? []).filter((x) => fits(say([x.es[0], x.en[0]]), say([x.es[1], x.en[1]]), say(x.detail)))
  const terms = WORDS.filter(([name, text]) => fits(say(name), say(text)))
  const none = data && !tabs.length && !rows.length && !terms.length

  return (
    <div className="page">
      <PageHead />
      <input type="search" className="find" autoFocus value={query} placeholder={t('Busca: ping, sombras, HAGS, limpieza…', 'Search: ping, shadows, HAGS, cleanup…')} aria-label={t('Buscar', 'Search')} onChange={(e) => setQuery(e.target.value)} />
      {none && <div className="card empty">{t('No encontré nada con esas palabras. Prueba con una sola.', 'Nothing found with those words. Try just one.')}</div>}
      {tabs.length > 0 && (
        <div className="card">
          <h3>{t('Pestañas', 'Tabs')}</h3>
          {tabs.map((g) => (
            <div className="entry" key={g.id}>
              <Icon name={g.id} />
              <div>
                <strong>{say(g.name)}</strong>
                <p>{say(g.does)} {say(g.why)}</p>
                {g.note && <p className="faint">{say(g.note)}</p>}
              </div>
              {g.id !== 'guide' && <button className="btn ghost" onClick={() => navigate(g.id)}>{t('Abrir', 'Open')}</button>}
            </div>
          ))}
        </div>
      )}
      {rows.length > 0 && (
        <div className="card">
          <h3>{t(`Ajustes de Windows (${rows.length})`, `Windows settings (${rows.length})`)}</h3>
          {(data?.groups ?? []).map((group) => {
            const items = rows.filter((x) => x.group === group.id)
            return items.length > 0 && (
              <section key={group.id}>
                <h4 className="caption">{say([group.es, group.en])}</h4>
                {items.map((x) => (
                  <div className="entry plain" key={x.id}>
                    <div>
                      <strong>{say([x.es[0], x.en[0]])}</strong>
                      <p>{x.detail ? say(x.detail) : say([x.es[1], x.en[1]])}</p>
                      <div className="row wrap"><Effects list={x.effects} />{x.risk === 'advanced' && <span className="pill warn">{t('Avanzado', 'Advanced')}</span>}{(x.state === 'applied' || x.state === 'native') && <span className="pill ok">{t('Activo', 'On')}</span>}{x.state === 'unsupported' && <span className="pill">{t('No aplica a este PC', 'Not for this PC')}</span>}</div>
                    </div>
                  </div>
                ))}
              </section>
            )
          })}
        </div>
      )}
      {terms.length > 0 && (
        <div className="card">
          <h3>{t('Palabras raras', 'Odd words')}</h3>
          {terms.map(([name, text]) => <div className="entry plain" key={name[1]}><div><strong>{say(name)}</strong><p>{say(text)}</p></div></div>)}
        </div>
      )}
    </div>
  )
}
