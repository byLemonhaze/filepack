const tabs = document.querySelector('.drawer-tabs');

if (tabs) {
  const buttons = tabs.querySelectorAll('button');
  const cards = document.querySelectorAll('.file-cards > li');
  const label = document.querySelector('#drawer-label');
  const count = document.querySelector('#drawer-count');

  tabs.addEventListener('click', event => {
    const selected = event.target.closest('button');
    if (!selected || selected.getAttribute('aria-pressed') === 'true') return;

    const category = selected.dataset.category;
    let visible = 0;

    for (const button of buttons) {
      button.setAttribute('aria-pressed', String(button === selected));
    }

    for (const card of cards) {
      card.hidden = Boolean(category && card.dataset.category !== category);
      if (!card.hidden) visible++;
    }

    label.textContent = category ? `${category} Collection` : 'General Collection';
    count.textContent = `${visible} ${visible === 1 ? 'package' : 'packages'}`;
  });

  tabs.hidden = false;
}
