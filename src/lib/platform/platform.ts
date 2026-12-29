export const isAndroid = /Android/.test(navigator.userAgent)
export const isWindows = /Windows/.test(navigator.userAgent)

// For the styles that differ on a phone.
document.documentElement.dataset.platform = isAndroid ? 'android' : 'desktop'
