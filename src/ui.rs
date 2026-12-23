
use bitflags::bitflags;

#[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
pub enum Key {
  ESC, ENTER,
  UP, DOWN, LEFT, RIGHT,
  PGUP, PGDN, INS, DEL, HOME, END,
  CHAR(char), FUN(u8),
}

bitflags! {
  // Attributes can be applied to flags types
  #[repr(transparent)]
  #[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
  pub struct KeyModifiers: u8 {
    const SHIFT   = 0b0000_0001;
    const CONTROL = 0b0000_0010;
    const ALT     = 0b0000_0100;
    const SUPER   = 0b0000_1000;
    const HYPER   = 0b0001_0000;
    const META    = 0b0010_0000;
    //
    const NONE    = 0b0000_0000;
  }
}

bitflags! {
  // only available if `KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES` has been enabled with `PushKeyboardEnhancementFlags`.
  //#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(transparent))]
  #[repr(transparent)]
  #[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
  pub struct KeyState: u8 {
    // The key event origins from the keypad.
    const KEYPAD = 0b0000_0001;
    // Caps Lock was enabled for this key event.
    // **Note:** this is set for the initial press of Caps Lock itself.
    const CAPS_LOCK = 0b0000_0010;
    // Num Lock was enabled for this key event.
    // **Note:** this is set for the initial press of Num Lock itself.
    const NUM_LOCK = 0b0000_0100;
    //
    const NONE = 0b0000_0000;
  }
}

#[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
pub enum KeyEventKind {
  Press,
  Repeat,
  Release,
}

#[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
pub struct KeyEvent {
  kind: KeyEventKind,
  key: Key,
  modifiers: KeyModifiers,
  state: KeyState,
}

#[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
pub enum MouseEventKind {
  Down(MouseButton), Up(MouseButton),
  Drag(MouseButton),
  Moved,
  ScrollDown, ScrollUp, ScrollLeft, ScrollRight,
}

#[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
pub struct MouseEvent {
    pub kind: MouseEventKind,
    pub column: u16,
    pub row: u16,
    pub modifiers: KeyModifiers,
}

#[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
pub enum Event {
  FocusGained,
  FocusLost,
  Key(KeyEvent),
  Mouse(MouseEvent),
  //Paste(String),
  Resize(u16, u16),
}

