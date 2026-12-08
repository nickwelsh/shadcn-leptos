const titles = {dialog: 'Edit profile', 'alert-dialog': 'Remove profile?', drawer: 'Notifications', sheet: 'Preferences'};

module.exports = ({add, pascal}) => {
  function pair(family, name, rustProps = '', jsxProps = '') {
    const mod = family.replaceAll('-', '_');
    const ui = `UI.${pascal(family)}`;
    const title = titles[family];
    const alert = family === 'alert-dialog';
    const drawer = family === 'drawer';
    const styled = drawer && name === 'styled-buttons';
    const triggerStyle = styled ? '.variant(button::ButtonVariant::Outline).size(button::ButtonSize::Sm)' : '';
    const closeStyle = styled ? '.size(button::ButtonSize::Xs).variant(button::ButtonVariant::Secondary)' : '';
    const description = alert ? 'This action cannot be undone.' : 'Choose how your profile appears.';
    const actions = alert
      ? `(${mod}_cancel(open).child("Cancel"), ${mod}_action(open, || {}).child("Remove"))`
      : `${mod}_close(open)${closeStyle}.child("Done")`;
    const buttons = alert
      ? `<${ui}Cancel>Cancel</${ui}Cancel><${ui}Action>Remove</${ui}Action>`
      : `<${ui}Close${styled ? ' render={<Button.Button variant="secondary" size="xs"/>}' : ''}>Done</${ui}Close>`;
    const content = `<${ui}Header><${ui}Title>${title}</${ui}Title><${ui}Description>${description}</${ui}Description></${ui}Header><${ui}Footer>${buttons}</${ui}Footer>`;
    add(family, name, `{ use crate::components::ui::${mod}::*;
      let open = RwSignal::new(false);
      (${mod}_trigger(open)${triggerStyle}.child("Open"), ${mod}(open, "${title}")${rustProps}.child((
        ${mod}_header().child((${mod}_title().child("${title}"), ${mod}_description().child("${description}"))),
        ${mod}_footer().child(${actions})))) }`,
      drawer
        ? `<${ui}${jsxProps}><${ui}Trigger${styled ? ' render={<Button.Button variant="outline" size="sm"/>}' : ''}>Open</${ui}Trigger><${ui}Content>${content}</${ui}Content></${ui}>`
        : `<${ui}Trigger><Button.Button>Open</Button.Button><${ui}${jsxProps}>${content}</${ui}></${ui}Trigger>`);
  }

  for (const family of Object.keys(titles)) pair(family, 'implicit');
  pair('drawer', 'styled-buttons');
  for (const size of ['default', 'sm']) pair('alert-dialog', size, `.size(AlertDialogSize::${pascal(size)})`, ` size="${size}"`);
  for (const side of ['top', 'right', 'bottom', 'left']) pair('sheet', side, `.side(SheetSide::${pascal(side)})`, ` side="${side}"`);
  for (const dir of ['down', 'up', 'left', 'right']) {
    for (const handle of [false, true]) pair('drawer', dir + (handle ? '-handle' : ''),
      `.swipe_direction(DrawerDirection::${pascal(dir)}).show_swipe_handle(${handle})`,
      ` swipeDirection="${dir}" showSwipeHandle={${handle}}`);
  }
  for (const family of ['dialog', 'sheet']) {
    pair(family, 'no-icon-close', '.show_close_button(false)', ' showCloseButton={false}');
    pair(family, 'persistent-backdrop', '.dismissable(false)', ' isDismissable={false}');
  }
  pair('alert-dialog', 'dismissable', '.dismissable(true)', ' isDismissable');
};

module.exports.open = async (page, family, caseName) => {
  const cell = page.locator(`[data-case="${family}/${caseName}"]`);
  await cell.getByRole('button', {name: 'Open', exact: true}).click();
  // The React surface is portalled out of its case. Locate it by accessible
  // name instead of assuming anything about the parent of the trigger.
  const modal = page.getByRole(family === 'alert-dialog' ? 'alertdialog' : 'dialog', {name: titles[family], exact: true});
  await modal.waitFor({state: 'visible'});
  await page.waitForFunction(module.exports.settled, family);
  return modal;
};

// Both runners wait for RAC and Base UI entry attributes and animations,
// not a fixed number of milliseconds after the trigger was pressed.
module.exports.settled = function(family) {
  const panelSlot = family === 'drawer' ? 'drawer-popup' : `${family}-content`;
  const nodes = [...document.querySelectorAll(`[data-slot="${panelSlot}"], [data-slot="${family}-overlay"]`)]
    .filter(el => el.getClientRects().length);
  return nodes.some(el=>el.dataset.slot===panelSlot) && nodes.every(el => !el.matches('[data-starting-style], [data-entering], [data-exiting], [data-ending-style]') &&
    el.getAnimations().every(a => a.playState === 'finished' || a.playState === 'idle'));
};
