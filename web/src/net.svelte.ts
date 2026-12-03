export const net = $state({ online: navigator.onLine })

addEventListener('online', () => (net.online = true))
addEventListener('offline', () => (net.online = false))
