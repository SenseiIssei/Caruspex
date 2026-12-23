// The start page without any of this is complete: every layer of the car is
// drawn, every download is listed. Nothing here runs unless something
// scrolls into view or is pressed.
{
  const car = document.querySelector(".car");
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

  // The text in the middle of the window says how much of the car is there.
  const middle = new IntersectionObserver((entries) => {
    for (const entry of entries) if (entry.isIntersecting) car.dataset.step = entry.target.dataset.step;
  }, { rootMargin: "-55% 0px -44% 0px" });
  document.querySelectorAll("[data-step]:not(.car)").forEach((part) => middle.observe(part));

  // Browsers without scroll-driven animations: come in once.
  if (!still && !CSS.supports("animation-timeline: view()")) {
    const seen = new IntersectionObserver((entries) => {
      for (const { isIntersecting, target } of entries) {
        if (!isIntersecting) continue;
        target.classList.remove("later");
        seen.unobserve(target);
      }
    }, { rootMargin: "0px 0px -10% 0px" });
    document.querySelectorAll(".shot, .numbers div").forEach((part) => {
      if (part.getBoundingClientRect().top < innerHeight) return;
      part.classList.add("later");
      seen.observe(part);
    });
  }

  // The download for this system stands out. There is none for the iPhone yet.
  const system = navigator.userAgent;
  const mine = /iPhone|iPad/.test(system) ? null : /Android/.test(system) ? ".apk"
    : /Windows/.test(system) ? "-setup.exe" : /Mac OS/.test(system) ? ".dmg" : /Linux/.test(system) ? ".AppImage" : null;
  if (mine) document.querySelector(`.downloads a[href$="${mine}"]`)?.classList.add("mine");

  document.querySelector(".search")?.addEventListener("submit", (event) => {
    event.preventDefault();
    const form = event.target;
    const code = form.c.value.replace(/\s+/g, "").toUpperCase();
    const known = /^[PCBU][0-3][0-9A-F]{3}$/.test(code);
    form.querySelector(".miss").hidden = known;
    if (known) location.href = `dtc/${code}.html`;
  });
}
