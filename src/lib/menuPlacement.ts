/** 右键菜单用未缩放的布局尺寸判断方向。两边都不够时退到视口内。 */
function placeAxis(anchor: number, size: number, viewport: number, reverseAnchor = anchor) {
  const margin = 8
  const gap = 3
  const limit = viewport - margin - size
  const backward = anchor + gap > limit
  const start = backward ? reverseAnchor - gap - size : anchor + gap
  return { position: Math.max(margin, Math.min(start, limit)), backward }
}

export function menuPlacement(
  anchor: { x: number; y: number; triggerTop?: number },
  menu: { offsetWidth: number; offsetHeight: number },
  viewport: { innerWidth: number; innerHeight: number }
) {
  const x = placeAxis(anchor.x, menu.offsetWidth, viewport.innerWidth)
  const y = placeAxis(anchor.y, menu.offsetHeight, viewport.innerHeight, anchor.triggerTop)
  return {
    left: x.position + 'px',
    top: y.position + 'px',
    transformOrigin: (x.backward ? 'right' : 'left') + ' ' + (y.backward ? 'bottom' : 'top')
  }
}
