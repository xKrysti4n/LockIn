class AlertEngine {
  private ctx: AudioContext | null = null;
  private enabled = true;

  constructor() {
    if (typeof window !== 'undefined') {
      const saved = localStorage.getItem('lockin_sound');
      if (saved !== null) {
        this.enabled = saved === '1';
      }
    }
  }

  isEnabled(): boolean {
    return this.enabled;
  }

  setEnabled(value: boolean): void {
    this.enabled = value;
    if (typeof window !== 'undefined') {
      localStorage.setItem('lockin_sound', value ? '1' : '0');
    }
    if (value) {
      this.unlock();
      this.playTick();
    }
  }

  unlock(): void {
    if (typeof window === 'undefined') return;
    try {
      if (!this.ctx) {
        const AudioCtx =
          window.AudioContext ||
          (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
        if (AudioCtx) {
          this.ctx = new AudioCtx();
        }
      }
      if (this.ctx && this.ctx.state === 'suspended') {
        void this.ctx.resume();
      }
    } catch {
      // Ignore audio init errors on restricted mobile contexts
    }
  }

  vibrate(pattern: number | number[]): void {
    if (typeof navigator !== 'undefined' && typeof navigator.vibrate === 'function') {
      try {
        navigator.vibrate(pattern);
      } catch {
        // iOS Safari does not support Vibration API
      }
    }
  }

  playReadyCheck(): void {
    this.vibrate([180, 90, 260, 90, 320]);
    if (!this.enabled) return;
    this.playNotes([
      { freq: 523.25, start: 0, duration: 0.14, gain: 0.22, type: 'triangle' },
      { freq: 659.25, start: 0.13, duration: 0.16, gain: 0.24, type: 'triangle' },
      { freq: 783.99, start: 0.26, duration: 0.24, gain: 0.28, type: 'sine' },
      { freq: 1046.5, start: 0.42, duration: 0.36, gain: 0.25, type: 'sine' },
    ]);
  }

  playYourTurn(): void {
    this.vibrate([120, 70, 160]);
    if (!this.enabled) return;
    this.playNotes([
      { freq: 587.33, start: 0, duration: 0.12, gain: 0.18, type: 'sine' },
      { freq: 880.0, start: 0.12, duration: 0.24, gain: 0.22, type: 'triangle' },
    ]);
  }

  playConfirm(): void {
    this.vibrate(45);
    if (!this.enabled) return;
    this.playNotes([
      { freq: 440, start: 0, duration: 0.08, gain: 0.16, type: 'triangle' },
      { freq: 659.25, start: 0.07, duration: 0.16, gain: 0.18, type: 'sine' },
    ]);
  }

  playTick(): void {
    this.vibrate(15);
    if (!this.enabled) return;
    this.playNotes([{ freq: 660, start: 0, duration: 0.05, gain: 0.08, type: 'sine' }]);
  }

  private playNotes(
    notes: Array<{
      freq: number;
      start: number;
      duration: number;
      gain: number;
      type: OscillatorType;
    }>
  ): void {
    this.unlock();
    if (!this.ctx) return;

    const now = this.ctx.currentTime;
    for (const n of notes) {
      try {
        const osc = this.ctx.createOscillator();
        const gain = this.ctx.createGain();
        osc.type = n.type;
        osc.frequency.setValueAtTime(n.freq, now + n.start);

        gain.gain.setValueAtTime(0.0001, now + n.start);
        gain.gain.exponentialRampToValueAtTime(n.gain, now + n.start + 0.02);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + n.start + n.duration);

        osc.connect(gain);
        gain.connect(this.ctx.destination);
        osc.start(now + n.start);
        osc.stop(now + n.start + n.duration + 0.02);
      } catch {
        // Ignore playback errors before first user gesture
      }
    }
  }
}

export const alerts = new AlertEngine();
