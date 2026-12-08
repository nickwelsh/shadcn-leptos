module.exports = ({add, pascal}) => {
  function pair(family, name, rust, jsx) {
    add(family, name, `{ use crate::components::ui::${family.replaceAll('-', '_')}::*; ${rust} }`, jsx);
  }
  const sizes = ['default', 'xs', 'sm', 'lg', 'icon', 'icon-xs', 'icon-sm', 'icon-lg'];
  const variants = ['default', 'outline', 'secondary', 'ghost', 'destructive', 'link'];

  function carousel(name, orientation, variant, size, slides = ['First', 'Second', 'Third']) {
    const vertical = orientation === 'vertical';
    const config = (orientation ? `.orientation(CarouselOrientation::${pascal(orientation)})` : '') +
      (vertical ? '.track_class("h-24")' : '') +
      (variant ? `.control_variant(button::ButtonVariant::${pascal(variant)})` : '') +
      (size ? `.control_size(button::ButtonSize::${pascal(size)})` : '');
    const props = (variant ? ` variant="${variant}"` : '') + (size ? ` size="${size}"` : '');
    const margin = vertical ? 'py-12' : 'px-12 py-4';
    pair('carousel', name,
      `html::div().class("${margin}").child(carousel("Slides")${config}.slides([${slides.map(JSON.stringify)}]))`,
      `<div className="${margin}"><UI.Carousel aria-label="Slides"${orientation ? ` orientation="${orientation}"` : ''}><UI.CarouselContent${vertical ? ' className="h-24"' : ''}>${slides.map(s=>`<UI.CarouselItem>${s}</UI.CarouselItem>`).join('')}</UI.CarouselContent><UI.CarouselPrevious${props}/><UI.CarouselNext${props}/></UI.Carousel></div>`);
  }
  carousel('implicit');
  carousel('horizontal', 'horizontal');
  carousel('vertical', 'vertical');
  carousel('single-slide', 'horizontal', null, null, ['Only slide']);
  // Button already exhausts the variant × size cross-product. Check each choice
  // once here to exercise the carousel's own defaults and class overrides.
  sizes.forEach((size,i) => carousel(`controls-${size}`, null, variants[i % variants.length], size));

  pair('pagination', 'controlled',
    `let p = RwSignal::new(1usize); pagination(p, 3usize).on_change(move |n| p.set(n)).render()`,
    `{React.createElement(function Pages() {
      const [p, set] = React.useState(1);
      return <UI.Pagination><UI.PaginationContent><UI.PaginationItem><UI.PaginationPrevious isDisabled={p===1} onPress={()=>set(p-1)}/></UI.PaginationItem>{[1,2,3].map(n=><UI.PaginationItem key={n}><UI.PaginationLink aria-label={'Page '+n} isActive={n===p} onPress={()=>set(n)}>{n}</UI.PaginationLink></UI.PaginationItem>)}<UI.PaginationItem><UI.PaginationNext isDisabled={p===3} onPress={()=>set(p+1)}/></UI.PaginationItem></UI.PaginationContent></UI.Pagination>
    })}`);
  for (const size of sizes) pair('pagination', `links-${size}`,
    `pagination_content().child((pagination_item().child(pagination_page(true,button::ButtonSize::${pascal(size)}).href("#one").child("1")), pagination_item().child(pagination_ellipsis()), pagination_item().child(pagination_page(false,button::ButtonSize::${pascal(size)}).href("#last").child("8"))))`,
    `<UI.PaginationContent><UI.PaginationItem><UI.PaginationLink href="#one" isActive size="${size}">1</UI.PaginationLink></UI.PaginationItem><UI.PaginationItem><UI.PaginationEllipsis/></UI.PaginationItem><UI.PaginationItem><UI.PaginationLink href="#last" size="${size}">8</UI.PaginationLink></UI.PaginationItem></UI.PaginationContent>`);
  pair('pagination', 'direction-labels',
    `pagination_content().child((pagination_item().child(pagination_previous("Newer").href("#newer")), pagination_item().child(pagination_next("Older").href("#older"))))`,
    `<UI.PaginationContent><UI.PaginationItem><UI.PaginationPrevious href="#newer" text="Newer"/></UI.PaginationItem><UI.PaginationItem><UI.PaginationNext href="#older" text="Older"/></UI.PaginationItem></UI.PaginationContent>`);

  for (const align of ['start','center','end']) pair('navigation-menu', `align-${align}`,
    `navigation_menu_aligned(NavigationMenuAlign::${pascal(align)}).child(navigation_menu_list().child((navigation_menu_item().child(navigation_menu_disclosure("Products", navigation_menu_link().href("#catalog").child("Catalog"))), navigation_menu_item().child(navigation_menu_active_link(true).href("#docs").child("Docs")))))`,
    `<UI.NavigationMenu align="${align}"><UI.NavigationMenuList><UI.NavigationMenuItem><UI.NavigationMenuTrigger>Products</UI.NavigationMenuTrigger><UI.NavigationMenuContent><UI.NavigationMenuLink href="#catalog">Catalog</UI.NavigationMenuLink></UI.NavigationMenuContent></UI.NavigationMenuItem><UI.NavigationMenuItem><UI.NavigationMenuLink href="#docs" active>Docs</UI.NavigationMenuLink></UI.NavigationMenuItem></UI.NavigationMenuList></UI.NavigationMenu>`);
  pair('navigation-menu', 'indicator',
    `navigation_menu().child(navigation_menu_list().child(navigation_menu_item().child((navigation_menu_link().href("#team").child("Team"),navigation_menu_indicator()))))`,
    `<UI.NavigationMenu><UI.NavigationMenuList><UI.NavigationMenuItem><UI.NavigationMenuLink href="#team">Team</UI.NavigationMenuLink><UI.NavigationMenuIndicator/></UI.NavigationMenuItem></UI.NavigationMenuList></UI.NavigationMenu>`);

  for (const orientation of ['horizontal','vertical']) for (const grip of [false,true]) {
    pair('resizable', `${orientation}-${grip ? 'grip' : 'plain'}`,
      `html::div().class("h-28").child(resizable("Resize panes").initial_percent(40.).vertical(${orientation==='vertical'}).with_handle(${grip}).panels("Preview", "Editor"))`,
      `<div className="h-28"><UI.ResizablePanelGroup orientation="${orientation}"><UI.ResizablePanel defaultSize="40%">Preview</UI.ResizablePanel><UI.ResizableHandle aria-label="Resize panes" withHandle={${grip}}/><UI.ResizablePanel defaultSize="60%">Editor</UI.ResizablePanel></UI.ResizablePanelGroup></div>`);
  }

  pair('slider','implicit','slider().label("Level").render()', '<UI.Slider aria-label="Level"/>');
  for (const orientation of ['horizontal','vertical']) for (const range of [false,true]) for (const disabled of [false,true]) {
    const name = `${orientation}-${range ? 'range' : 'single'}${disabled ? '-disabled' : ''}`;
    pair('slider',name,
      `slider().label("Level").vertical(${orientation === 'vertical'}).min(10.).max(50.).step(5.).${range ? 'default_values([20.,40.])' : 'default_value(20.)'}.disabled(${disabled}).render()`,
      `<UI.Slider aria-label="Level" minValue={10} maxValue={50} step={5} defaultValue={${range ? '[20,40]' : '20'}} orientation="${orientation}" isDisabled={${disabled}}/>`);
  }

  for (const [name, length, split, value, disabled] of [
    ['empty',6,0,'',false], ['split',6,3,'',false], ['filled',4,0,'2841',false], ['disabled',4,0,'28',true],
  ]) {
    const slots = (from,to) => `<UI.InputOTPGroup>${Array.from({length:to-from},(_,i)=>`<UI.InputOTPSlot index={${from+i}}/>`).join('')}</UI.InputOTPGroup>`;
    pair('input-otp',name,
      `input_otp("Verification code").length(${length})${split ? `.split_after(${split})` : ''}${value ? `.value(String::from("${value}"))` : ''}.disabled(${disabled}).render()`,
      `<UI.InputOTP aria-label="Verification code" maxLength={${length}}${value ? ` value="${value}" onChange={()=>{}}` : ''} disabled={${disabled}}>${split ? `${slots(0,split)}<UI.InputOTPSeparator/>${slots(split,length)}` : slots(0,length)}</UI.InputOTP>`);
  }
};
