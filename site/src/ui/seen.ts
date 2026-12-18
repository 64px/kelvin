declare global {
  interface Window {
    posthog?: { capture(event: string, props?: Record<string, unknown>): void };
  }
}

export function trackSections(sections: Iterable<Element>): void {
  const io = new IntersectionObserver(
    (entries) => {
      for (const e of entries) {
        if (!e.isIntersecting) continue;
        io.unobserve(e.target);
        window.posthog?.capture('section_viewed', { section: e.target.id, page: location.pathname });
      }
    },
    { threshold: 0.25 },
  );
  for (const s of sections) io.observe(s);
}
