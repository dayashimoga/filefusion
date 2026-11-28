/**
 * Svelte 5 Reactive Theme Store using Runes ($state).
 * Manages light/dark mode with local storage persistence and system preference sync.
 */

export type ThemeMode = 'dark' | 'light';

class ThemeStore {
  mode = $state<ThemeMode>('dark');

  constructor() {
    if (typeof window !== 'undefined') {
      try {
        const stored = window.localStorage?.getItem?.('filefusion_theme') as ThemeMode | null;
        if (stored === 'light' || stored === 'dark') {
          this.mode = stored;
        } else if (window.matchMedia?.('(prefers-color-scheme: light)')?.matches) {
          this.mode = 'light';
        }
      } catch {
        // Fallback to default dark mode
      }
      this.applyTheme(this.mode);

      // Listen for OS theme changes if user has not explicitly set preference
      try {
        window.matchMedia?.('(prefers-color-scheme: light)')?.addEventListener?.('change', (e) => {
          try {
            if (!window.localStorage?.getItem?.('filefusion_theme')) {
              this.setTheme(e.matches ? 'light' : 'dark');
            }
          } catch {
            // Safe fallback
          }
        });
      } catch {
        // Ignore in environments without matchMedia
      }
    }
  }

  setTheme(newMode: ThemeMode) {
    this.mode = newMode;
    if (typeof window !== 'undefined') {
      try {
        window.localStorage?.setItem?.('filefusion_theme', newMode);
      } catch {
        // Ignore write errors (e.g. private mode)
      }
      this.applyTheme(newMode);
    }
  }

  toggleTheme() {
    this.setTheme(this.mode === 'dark' ? 'light' : 'dark');
  }

  private applyTheme(mode: ThemeMode) {
    if (typeof document !== 'undefined') {
      document.documentElement.setAttribute('data-theme', mode);
    }
  }
}

export const theme = new ThemeStore();
