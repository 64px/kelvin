import { el } from './dom';

export const shotUrl = (name: string) => `/shots/${name}.webp?v=${import.meta.env.VITE_KELVIN_VERSION}`;

export function preload(host: Element, names: string[]): void {
  const io = new IntersectionObserver(
    ([e]) => {
      if (!e.isIntersecting) return;
      io.disconnect();
      for (const n of names) new Image().src = shotUrl(n);
    },
    { rootMargin: '100% 0px' },
  );
  io.observe(host);
}

export function crossfade(win: HTMLElement): (name: string, alt: string) => void {
  const imgs = [el('img'), el('img')];
  for (const img of imgs) {
    img.width = 2560;
    img.height = 1600;
    img.decoding = 'async';
    win.append(img);
  }
  let front = 0;
  let token = 0;
  let current = '';

  return (name, alt) => {
    if (name === current) {
      imgs[front].alt = alt;
      return;
    }
    current = name;
    const mine = ++token;
    const back = imgs[1 - front];
    let shown = false;
    // Forced by the HTML image element: a cached source is `complete` at once and still fires `load`.
    const reveal = () => {
      if (mine !== token || shown) return;
      shown = true;
      back.alt = alt;
      back.classList.add('on');
      imgs[front].classList.remove('on');
      imgs[front].alt = '';
      front = 1 - front;
    };
    back.onload = reveal;
    back.onerror = () => {
      back.onerror = null;
      back.src = shotUrl('board');
    };
    back.src = shotUrl(name);
    if (back.complete && back.naturalWidth > 0) reveal();
  };
}
