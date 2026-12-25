export type AppTheme = 'obsidian' | 'hextech';

const STORAGE_KEY = 'lockin_theme';

class ThemeManager {
  current = $state<AppTheme>('obsidian');

  init(): void {
    if (typeof window === 'undefined') return;
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === 'obsidian' || saved === 'hextech') {
      this.current = saved;
    } else {
      this.current = 'obsidian';
      localStorage.setItem(STORAGE_KEY, 'obsidian');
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
    this.set(this.current === 'obsidian' ? 'hextech' : 'obsidian');
  }

  private apply(): void {
    if (typeof document === 'undefined') return;
    document.documentElement.setAttribute('data-theme', this.current);
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) {
      meta.setAttribute('content', this.current === 'hextech' ? '#070910' : '#06070b');
    }
  }
}

export const theme = new ThemeManager();
