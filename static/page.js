document
  .querySelector(`nav a[href="${location.pathname}"]`)
  ?.setAttribute('aria-current', 'page');

let next = document.querySelector('link[rel=next]');
let prev = document.querySelector('link[rel=prev]');
let shortcuts = document.querySelector('#shortcuts');
let up = document.querySelector('link[rel=up]');

document.addEventListener('keydown', (event) => {
  if (event.altKey || event.ctrlKey || event.metaKey) {
    return;
  }

  if (event.key === '?') {
    shortcuts.togglePopover();
    return;
  }

  let arrow = event.key === 'ArrowLeft' || event.key === 'ArrowRight';
  if (arrow && event.target.matches('audio, video, input, textarea, select')) {
    return;
  }

  let link = event.key === 'ArrowLeft' || event.key === 'p' ? prev
    : event.key === 'ArrowRight' || event.key === 'n' ? next
    : event.key === 'u' ? up
    : null;

  if (link !== null) {
    window.location = link.href;
  }
});

const listHeading = document.querySelector('.catalogue-heading:has(+ .catalogue-drawer .package-ledger)');
const switchHost = listHeading || document.querySelector('.file-cards > li');

if (switchHost) {
  const view = document.createElement('nav');
  view.className = 'catalogue-view';
  view.setAttribute('aria-label', 'Package view');

  const search = new URLSearchParams(location.search);
  const sortParams = new URLSearchParams();
  for (const key of ['sort', 'order']) {
    if (search.has(key)) sortParams.set(key, search.get(key));
  }

  for (const [name, href] of [['Covers', '/'], ['List', '/packages']]) {
    const current = name === (listHeading ? 'List' : 'Covers');
    const segment = document.createElement(current ? 'span' : 'a');
    segment.textContent = name;
    if (current) {
      segment.setAttribute('aria-current', 'page');
    } else {
      segment.href = sortParams.size ? href + '?' + sortParams : href;
      segment.setAttribute('aria-label', name === 'List' ? 'List, sort packages' : 'Covers, browse artwork');
    }
    view.append(segment);
  }
  if (listHeading) listHeading.append(view);
  else switchHost.prepend(view);
}
