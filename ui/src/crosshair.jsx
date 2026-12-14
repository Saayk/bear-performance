// Bear Performance — by Bear Client · developed by Saayk · MIT License
// The crosshair overlay window: transparent, click-through, kept centred and on top by Rust
// (src-tauri/src/crosshair.rs). It only draws; settings arrive as a "crosshair" event.
import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { Reticle } from './Reticle.jsx'

function Overlay() {
  const [cfg, setCfg] = useState(null)
  const [dpr, setDpr] = useState(window.devicePixelRatio || 1)
  useEffect(() => {
    invoke('crosshair_config').then(setCfg).catch(() => undefined)
    const off = listen('crosshair', (e) => setCfg(e.payload))
    const zoom = () => setDpr(window.devicePixelRatio || 1)
    window.addEventListener('resize', zoom)
    return () => { off.then((f) => f()); window.removeEventListener('resize', zoom) }
  }, [])
  if (!cfg?.on) return null
  // The window is 200 physical pixels square; draw in physical pixels whatever the Windows scale.
  return <Reticle cfg={cfg} box={200} scale={1 / dpr} />
}

createRoot(document.getElementById('root')).render(<Overlay />)
