const CACHE_NAME = 'innoforge-v7';

const STATIC_ASSETS = [
    '/static/style.css',
    '/static/i18n.js',
    '/static/manifest.json'
];

self.addEventListener('install', (event) => {
    event.waitUntil(
        caches.open(CACHE_NAME).then((cache) => cache.addAll(STATIC_ASSETS))
    );
    self.skipWaiting();
});

self.addEventListener('activate', (event) => {
    event.waitUntil(
        caches.keys().then((names) =>
            Promise.all(
                names.filter((n) => n !== CACHE_NAME).map((n) => caches.delete(n))
            )
        )
    );
    self.clients.claim();
});

self.addEventListener('fetch', (event) => {
    if (event.request.method !== 'GET') return;
    const url = new URL(event.request.url);

    // Network-first for API calls (no stale cache fallback on API errors; explicit 503 if offline)
    if (url.pathname.startsWith('/api/')) {
        event.respondWith(
            fetch(event.request).catch(() =>
                caches.match(event.request).then((r) => r || new Response('Offline', { status: 503 }))
            )
        );
        return;
    }

    // Network-first for static assets so server ETag / no-cache updates apply immediately
    if (url.pathname.startsWith('/static/')) {
        event.respondWith(
            fetch(event.request)
                .then((resp) => {
                    if (resp && resp.ok) {
                        const clone = resp.clone();
                        caches.open(CACHE_NAME).then((c) => c.put(event.request, clone));
                    }
                    return resp;
                })
                .catch(() =>
                    caches.match(event.request).then((r) => r || new Response('Offline', { status: 503 }))
                )
        );
        return;
    }

    // Network-first for pages
    event.respondWith(
        fetch(event.request).catch(() =>
            caches.match(event.request).then((r) => r || new Response('Offline', { status: 503 }))
        )
    );
});
