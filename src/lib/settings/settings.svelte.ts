type Theme = 'light' | 'dark'

function load<T>(key: string, fallback: T): T {
  try {
    return (JSON.parse(localStorage.getItem(key) ?? 'null') as T) ?? fallback
  } catch {
    return fallback
  }
}

const system: Theme = matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'

class Settings {
  theme = $state<Theme>(load('theme', system))
  showHidden = $state(load('showHidden', false))

  constructor() {
    $effect.root(() => {
      $effect(() => {
        document.documentElement.dataset.theme = this.theme
        localStorage.setItem('theme', JSON.stringify(this.theme))
      })
      $effect(() => localStorage.setItem('showHidden', JSON.stringify(this.showHidden)))
    })
  }
}

export const settings = new Settings()
