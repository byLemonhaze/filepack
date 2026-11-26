const tabs = document.querySelector('.drawer-tabs');

if (tabs) {
  const buttons = tabs.querySelectorAll('button');
  const cards = document.querySelectorAll('.file-cards > li');
  const label = document.querySelector('#drawer-label');
  const count = document.querySelector('#drawer-count');

  // Announce each media type once in the phone's single-column list.
  for (const card of cards) {
    if (card.dataset.category === card.previousElementSibling?.dataset.category) continue;
    const heading = document.createElement('h2');
    heading.className = 'media-heading';
    heading.textContent = card.dataset.category;
    card.prepend(heading);
  }
  document.querySelector('.file-cards').classList.add('grouped');

  function selectCategory(selected) {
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
  }

  tabs.addEventListener('click', event => {
    const selected = event.target.closest('button');
    if (selected && selected.getAttribute('aria-pressed') !== 'true') selectCategory(selected);
  });

  const phone = matchMedia('(width < 760px)');
  phone.addEventListener('change', event => {
    if (event.matches) selectCategory(buttons[0]);
  });

  tabs.hidden = false;
}
