import { store } from './store.svelte';

function urlBase64ToUint8Array(base64String: string): Uint8Array<ArrayBuffer> {
  const padding = '='.repeat((4 - (base64String.length % 4)) % 4);
  const base64 = (base64String + padding).replace(/-/g, '+').replace(/_/g, '/');
  const raw = window.atob(base64);
  const output = new Uint8Array(new ArrayBuffer(raw.length));
  for (let i = 0; i < raw.length; i += 1) {
    output[i] = raw.charCodeAt(i);
  }
  return output;
}

class PushClient {
  isSecure = $state(false);
  isIos = $state(false);
  isStandalone = $state(false);
  supported = $state(false);
  subscribed = $state(false);
  busy = $state(false);
  permission = $state<NotificationPermission>('default');

  async init(): Promise<void> {
    if (typeof window === 'undefined') return;

    this.isSecure = window.isSecureContext;
    const ua = navigator.userAgent || '';
    this.isIos = /iPad|iPhone|iPod/.test(ua);
    this.isStandalone =
      window.matchMedia('(display-mode: standalone)').matches ||
      (navigator as unknown as { standalone?: boolean }).standalone === true;

    this.supported =
      this.isSecure &&
      'serviceWorker' in navigator &&
      'PushManager' in window &&
      'Notification' in window;

    if ('Notification' in window) {
      this.permission = Notification.permission;
    }

    if (this.supported) {
      try {
        const reg = await navigator.serviceWorker.ready;
        const existing = await reg.pushManager.getSubscription();
        this.subscribed = Boolean(existing);
      } catch {
        this.subscribed = false;
      }
    }
  }

  async enable(): Promise<void> {
    if (!this.supported || !store.token) return;
    this.busy = true;
    try {
      const perm = await Notification.requestPermission();
      this.permission = perm;
      if (perm !== 'granted') {
        store.showToast('Notification permission was denied', 'error');
        return;
      }

      const keyRes = await fetch(
        store.apiUrl(`/api/push/vapid-key?token=${encodeURIComponent(store.token)}`)
      );
      if (!keyRes.ok) {
        store.showToast('Could not fetch VAPID key from PC agent', 'error');
        return;
      }
      const { publicKey } = (await keyRes.json()) as { publicKey: string };

      const reg = await navigator.serviceWorker.ready;
      const sub = await reg.pushManager.subscribe({
        userVisibleOnly: true,
        applicationServerKey: urlBase64ToUint8Array(publicKey),
      });

      const subJson = sub.toJSON();
      const saveRes = await fetch(
        store.apiUrl(`/api/push/subscribe?token=${encodeURIComponent(store.token)}`),
        {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          endpoint: subJson.endpoint,
          keys: subJson.keys,
        }),
      });

      if (!saveRes.ok) {
        store.showToast('Failed to register push subscription on PC', 'error');
        return;
      }

      this.subscribed = true;
      store.showToast('Locked-screen Push Notifications enabled!', 'success');
    } catch (err) {
      store.showToast(
        err instanceof Error ? err.message : 'Could not enable push notifications',
        'error'
      );
    } finally {
      this.busy = false;
    }
  }

  async disable(): Promise<void> {
    if (!this.supported) return;
    this.busy = true;
    try {
      const reg = await navigator.serviceWorker.ready;
      const sub = await reg.pushManager.getSubscription();
      if (sub) {
        const endpoint = sub.endpoint;
        await sub.unsubscribe();
        if (store.token) {
          await fetch(
            store.apiUrl(`/api/push/unsubscribe?token=${encodeURIComponent(store.token)}`),
            {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ endpoint }),
          });
        }
      }
      this.subscribed = false;
      store.showToast('Push notifications disabled', 'info');
    } catch {
      store.showToast('Could not disable push notifications', 'error');
    } finally {
      this.busy = false;
    }
  }

  async sendTest(): Promise<void> {
    if (!store.token) return;
    this.busy = true;
    try {
      const res = await fetch(
        store.apiUrl(`/api/push/test?token=${encodeURIComponent(store.token)}`),
        {
        method: 'POST',
      });
      if (!res.ok) {
        store.showToast('Test push failed', 'error');
        return;
      }
      const data = (await res.json()) as { sent: number; failed: number; errors: string[] };
      if (data.sent > 0) {
        store.showToast('Test notification sent! Lock your phone to check.', 'success');
      } else {
        store.showToast(data.errors[0] || 'No active push subscribers', 'error');
      }
    } catch {
      store.showToast('Could not send test notification', 'error');
    } finally {
      this.busy = false;
    }
  }
}

export const pushClient = new PushClient();
