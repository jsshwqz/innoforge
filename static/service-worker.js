const CACHE_NAME = 'innoforge-v8';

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

// 本 Service Worker 注册于 /static/service-worker.js，默认作用域仅为 /static/。
// 仅拦截静态资源请求，不再保留无法命中的 /api/ 与页面拦截死分支。
self.addEventListener('fetch', (event) => {
    if (event.request.method !== 'GET') return;
    const url = new URL(event.request.url);
    if (!url.pathname.startsWith('/static/')) return;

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
});
