import { store } from './store.svelte';

interface BeforeInstallPromptEvent extends Event {
  readonly platforms: string[];
  readonly userChoice: Promise<{ outcome: 'accepted' | 'dismissed'; platform: string }>;
  prompt(): Promise<void>;
}

class PwaInstallManager {
  isSecure = $state(false);
  isStandalone = $state(false);
  isIos = $state(false);
  isAndroid = $state(false);
  canPromptInstall = $state(false);
  installing = $state(false);

  private deferredPrompt: BeforeInstallPromptEvent | null = null;
  private initialized = false;

  init(): void {
    if (typeof window === 'undefined' || this.initialized) return;
    this.initialized = true;

    this.isSecure = window.isSecureContext;
    const ua = navigator.userAgent || '';
    this.isIos = /iPad|iPhone|iPod/.test(ua);
    this.isAndroid = /Android/i.test(ua);

    const checkStandalone = () => {
      this.isStandalone =
        window.matchMedia('(display-mode: standalone)').matches ||
        (navigator as unknown as { standalone?: boolean }).standalone === true;
    };
    checkStandalone();

    window.matchMedia('(display-mode: standalone)').addEventListener('change', checkStandalone);

    window.addEventListener('beforeinstallprompt', (e) => {
      e.preventDefault();
      this.deferredPrompt = e as BeforeInstallPromptEvent;
      this.canPromptInstall = true;
    });

    window.addEventListener('appinstalled', () => {
      this.deferredPrompt = null;
      this.canPromptInstall = false;
      this.isStandalone = true;
      store.showToast('LockIn zainstalowano na ekranie głównym!', 'success');
    });
  }

  async promptInstall(): Promise<void> {
    if (!this.deferredPrompt) return;
    this.installing = true;
    try {
      await this.deferredPrompt.prompt();
      const choice = await this.deferredPrompt.userChoice;
      if (choice.outcome === 'accepted') {
        this.deferredPrompt = null;
        this.canPromptInstall = false;
      }
    } catch {
      store.showToast('Użyj menu przeglądarki → Zainstaluj aplikację', 'info');
    } finally {
      this.installing = false;
    }
  }
}

export const pwaInstall = new PwaInstallManager();
