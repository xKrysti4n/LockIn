export type AppTheme = 'opencode' | 'hextech';

const STORAGE_KEY = 'lockin_theme';

class ThemeManager {
  current = $state<AppTheme>('opencode');

  init(): void {
    if (typeof window === 'undefined') return;
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === 'opencode' || saved === 'hextech') {
      this.current = saved;
    }
    this.apply();
  }

  set(next: AppTheme): void {
    this.current = next;
    if (typeof window !== 'undefined') {
      localStorage.setItem(STORAGE_KEY, next);
    }
    this.apply();
  }

  toggle(): void {
    this.set(this.current === 'opencode' ? 'hextech' : 'opencode');
  }

  private apply(): void {
    if (typeof document === 'undefined') return;
    document.documentElement.setAttribute('data-theme', this.current);
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) {
      meta.setAttribute('content', this.current === 'hextech' ? '#090b10' : '#0a0a0a');
    }
  }
}

export const theme = new ThemeManager();
