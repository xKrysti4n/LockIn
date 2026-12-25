export type AppTheme = 'dark' | 'light';

const STORAGE_KEY = 'lockin_theme';

class ThemeManager {
  current = $state<AppTheme>('dark');

  init(): void {
    if (typeof window === 'undefined') return;
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === 'dark' || saved === 'light') {
      this.current = saved;
    } else {
      this.current = 'dark';
      localStorage.setItem(STORAGE_KEY, 'dark');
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
    this.set(this.current === 'dark' ? 'light' : 'dark');
  }

  private apply(): void {
    if (typeof document === 'undefined') return;
    document.documentElement.setAttribute('data-theme', this.current);
    document.documentElement.classList.toggle('dark', this.current === 'dark');
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) {
      meta.setAttribute('content', this.current === 'light' ? '#fbfbfb' : '#0c0c0c');
    }
  }
}

export const theme = new ThemeManager();
