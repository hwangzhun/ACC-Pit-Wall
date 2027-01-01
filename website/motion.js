import { onMounted, onUnmounted } from 'vue'

export function useMotion() {
  let observer, frame
  let reduced
  let meter, car
  function paint() {
    frame = null
    const range = document.documentElement.scrollHeight - innerHeight
    const progress = range > 0 ? Math.min(1, Math.max(0, scrollY / range)) : 0
    meter.style.transform = 'scaleX(' + progress + ')'
    if (scrollY <= innerHeight * 2) {
      car.style.setProperty(
        '--travel',
        -Math.min(1, Math.max(0, scrollY / innerHeight)) * 4 + '%',
      )
    }
  }
  function update() {
    if (!frame) frame = requestAnimationFrame(paint)
  }
  function stop() {
    observer?.disconnect()
    cancelAnimationFrame(frame)
    frame = null
    window.removeEventListener('scroll', update)
    window.removeEventListener('resize', update)
  }
  function start() {
    stop()
    if (reduced.matches) return
    if ('IntersectionObserver' in window) {
      observer = new IntersectionObserver(
        (entries) => {
          for (const { target, isIntersecting } of entries) {
            if (!isIntersecting) continue
            target.classList.add('arrive')
            observer.unobserve(target)
          }
        },
        { rootMargin: '0px 0px -5% 0px' },
      )
      document
        .querySelectorAll(
          '.benefits article,.heading,.gallery,#weekend .wrap,#community>div',
        )
        .forEach((el) => observer.observe(el))
    }
    window.addEventListener('scroll', update, { passive: true })
    window.addEventListener('resize', update)
    update()
  }
  onMounted(() => {
    reduced = matchMedia('(prefers-reduced-motion: reduce)')
    meter = document.querySelector('.lap-progress div')
    car = document.querySelector('.car')
    reduced.addEventListener('change', start)
    start()
  })
  onUnmounted(() => {
    stop()
    reduced.removeEventListener('change', start)
  })
}
