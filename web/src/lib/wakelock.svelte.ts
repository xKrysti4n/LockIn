export class WakeLockManager {
  supported = $state(false);
  active = $state(false);
  desired = $state(true);

  private sentinel: WakeLockSentinel | null = null;

  constructor() {
    if (typeof navigator !== 'undefined' && 'wakeLock' in navigator) {
      this.supported = true;
      document.addEventListener('visibilitychange', () => {
        if (document.visibilityState === 'visible' && this.desired && !this.sentinel) {
          void this.acquire();
        }
      });
    }
  }

  async setDesired(value: boolean): Promise<void> {
    this.desired = value;
    if (value) {
      await this.acquire();
    } else {
      await this.release();
    }
  }

  async acquire(): Promise<void> {
    if (!this.supported || !this.desired || this.sentinel) return;
    try {
      this.sentinel = await navigator.wakeLock.request('screen');
      this.active = true;
      this.sentinel.addEventListener('release', () => {
        this.sentinel = null;
        this.active = false;
      });
    } catch {
      this.active = false;
    }
  }

  async release(): Promise<void> {
    if (!this.sentinel) {
      this.active = false;
      return;
    }
    try {
      await this.sentinel.release();
    } catch {
      // ignore
    } finally {
      this.sentinel = null;
      this.active = false;
    }
  }
}

export const wakeLock = new WakeLockManager();
