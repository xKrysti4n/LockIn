/// <reference lib="webworker" />

declare const self: ServiceWorkerGlobalScope & {
  __WB_MANIFEST: Array<{ url: string; revision?: string | null }>;
};

const CACHE_NAME = 'lockin-app-v4';
const PRECACHE_URLS = (self.__WB_MANIFEST || []).map((entry) => entry.url);

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(CACHE_NAME)
      .then((cache) => cache.addAll(PRECACHE_URLS))
      .catch(() => {})
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(keys.filter((k) => k !== CACHE_NAME).map((k) => caches.delete(k)))
      )
      .then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', (event) => {
  const url = new URL(event.request.url);
  if (
    event.request.method !== 'GET' ||
    url.origin !== self.location.origin ||
    url.pathname.startsWith('/api/') ||
    url.pathname.startsWith('/ws') ||
    url.pathname === '/pair'
  ) {
    return;
  }

  event.respondWith(
    fetch(event.request)
      .then((response) => {
        if (response.ok) {
          const copy = response.clone();
          void caches.open(CACHE_NAME).then((cache) => cache.put(event.request, copy));
        }
        return response;
      })
      .catch(() =>
        caches
          .match(event.request)
          .then((cached) => cached || caches.match(new URL('./index.html', self.registration.scope)))
      ) as Promise<Response>
  );
});

interface LockInPushData {
  title?: string;
  body?: string;
  tag?: string;
  url?: string;
  kind?: string;
}

self.addEventListener('push', (event) => {
  const scope = self.registration.scope;
  let data: LockInPushData = {
    title: 'LockIn',
    body: 'Match update — open LockIn now.',
    tag: 'lockin-alert',
    url: scope,
  };

  if (event.data) {
    try {
      data = { ...data, ...(event.data.json() as LockInPushData) };
    } catch {
      data.body = event.data.text();
    }
  }

  const iconUrl = new URL('./pwa-192x192.png', scope).href;
  const options: NotificationOptions & { vibrate?: number[]; renotify?: boolean } = {
    body: data.body || 'Open LockIn to respond.',
    icon: iconUrl,
    badge: iconUrl,
    tag: data.tag || 'lockin-alert',
    renotify: true,
    requireInteraction: data.kind === 'ready_check',
    vibrate: data.kind === 'ready_check' ? [220, 90, 280, 90, 340] : [140, 70, 180],
    data: { url: data.url && data.url !== '/' ? data.url : scope },
  };

  event.waitUntil(self.registration.showNotification(data.title || 'LockIn', options));
});

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  const targetUrl =
    (event.notification.data as { url?: string } | null)?.url || self.registration.scope;

  event.waitUntil(
    self.clients.matchAll({ type: 'window', includeUncontrolled: true }).then((clientList) => {
      for (const client of clientList) {
        if ('focus' in client) {
          return client.focus();
        }
      }
      if (self.clients.openWindow) {
        return self.clients.openWindow(targetUrl);
      }
      return undefined;
    })
  );
});
