import { detect, type Platform } from '~/data/downloads'

export function usePlatform() {
  const platform = useState<Platform>('platform', () => 'macos')
  const detected = useState<Platform | null>('detected', () => null)
  const mobile = useState('mobile', () => false)
  onMounted(() => {
    if (detected.value || mobile.value) return
    const visitor = detect(navigator.userAgent)
    mobile.value = visitor.mobile
    detected.value = visitor.platform
    if (visitor.platform) platform.value = visitor.platform
  })
  return { platform, detected, mobile }
}
