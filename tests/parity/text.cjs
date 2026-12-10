module.exports = ({add, pascal}) => {
  // Render the upstream typography examples themselves, including their text.
  const copy = {
    h1:'Taxing Laughter: The Joke Tax Chronicles', h2:'The People of the Kingdom',
    h3:'The Joke Tax', h4:'People stopped telling jokes',
    p:'The king, seeing how much happier his subjects were, realized the error of his ways and repealed the joke tax.',
    blockquote:'"After all," he said, "everyone enjoys a good joke, so it\'s only fair that they should pay for the privilege."',
    'inline-code':'@radix-ui/react-alert-dialog',
    lead:'A modal dialog that interrupts the user with important content and expects a response.',
    large:'Are you absolutely sure?', small:'Email address', muted:'Enter your email address.',
  };
  for (const [name,text] of Object.entries(copy)) {
    add('typography', name, `typography::${name.replace('-','_')}().child(${JSON.stringify(text)})`, `<UI.Typography${pascal(name)}/>`);
  }
  add('typography','list','typography::list().child((html::li().child("1st level of puns: 5 gold coins"),html::li().child("2nd level of jokes: 10 gold coins"),html::li().child("3rd level of one-liners : 20 gold coins")))','<UI.TypographyList/>');
  for (const dir of ['ltr','rtl']) {
    // WebKit reports en-Arab as LTR. Use a locale with the requested writing direction.
    add('direction',dir,`direction::direction("${dir}").child("First · ثاني")`,
      `<UI.DirectionProvider locale="${dir === 'rtl' ? 'ar' : 'en'}">{React.createElement(function Label(){return <div dir={UI.useDirection()}>First · ثاني</div>})}</UI.DirectionProvider>`);
  }
};
