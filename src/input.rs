use raylib::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Input {
    Apostrophe,
    Comma,
    Minus,
    Period,
    Slash,
    Num0,
    Num1,
    Num2,
    Num3,
    Num4,
    Num5,
    Num6,
    Num7,
    Num8,
    Num9,
    Semicolon,
    Equal,
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    LeftBracket,
    Backslash,
    RightBracket,
    Grave,
    Space,
    Escape,
    Enter,
    Tab,
    Backspace,
    Insert,
    Delete,
    Right,
    Left,
    Down,
    Up,
    PageUp,
    PageDown,
    Home,
    End,
    CapsLock,
    ScrollLock,
    NumLock,
    PrintScreen,
    Pause,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    Shift,
    Control,
    Alt,
    Super,
    Back,
    Menu,
    MouseLeft,
    MouseRight,
    MouseMiddle,
}

type InputMap<F, G> = std::iter::Chain<
    std::iter::Map<std::iter::Copied<std::slice::Iter<'static, MouseButton>>, F>,
    std::iter::Map<std::iter::Copied<std::slice::Iter<'static, KeyboardKey>>, G>,
>;

impl Input {
    pub const fn mouse_buttons(self) -> &'static [MouseButton] {
        use MouseButton::*;
        match self {
            Self::MouseLeft => &[MOUSE_BUTTON_LEFT],
            Self::MouseRight => &[MOUSE_BUTTON_RIGHT],
            Self::MouseMiddle => &[MOUSE_BUTTON_MIDDLE],
            Self::Back => &[MOUSE_BUTTON_BACK],
            _ => &[],
        }
    }

    pub const fn keys(self) -> &'static [KeyboardKey] {
        use KeyboardKey::*;
        // TODO: what about KEY_KP_ADD? its alias is shift + `=`
        match self {
            Self::Apostrophe => &[KEY_APOSTROPHE],
            Self::Comma => &[KEY_COMMA],
            Self::Minus => &[KEY_MINUS, KEY_KP_SUBTRACT],
            Self::Period => &[KEY_PERIOD, KEY_KP_DECIMAL],
            Self::Slash => &[KEY_SLASH, KEY_KP_DIVIDE],
            // TODO: how does numlock interact with this?
            Self::Num0 => &[KEY_ZERO, KEY_KP_0],
            Self::Num1 => &[KEY_ONE, KEY_KP_1],
            Self::Num2 => &[KEY_TWO, KEY_KP_2],
            Self::Num3 => &[KEY_THREE, KEY_KP_3],
            Self::Num4 => &[KEY_FOUR, KEY_KP_4],
            Self::Num5 => &[KEY_FIVE, KEY_KP_5],
            Self::Num6 => &[KEY_SIX, KEY_KP_6],
            Self::Num7 => &[KEY_SEVEN, KEY_KP_7],
            Self::Num8 => &[KEY_EIGHT, KEY_KP_8],
            Self::Num9 => &[KEY_NINE, KEY_KP_9],
            Self::Semicolon => &[KEY_SEMICOLON],
            Self::Equal => &[KEY_EQUAL, KEY_KP_EQUAL],
            Self::A => &[KEY_A],
            Self::B => &[KEY_B],
            Self::C => &[KEY_C],
            Self::D => &[KEY_D],
            Self::E => &[KEY_E],
            Self::F => &[KEY_F],
            Self::G => &[KEY_G],
            Self::H => &[KEY_H],
            Self::I => &[KEY_I],
            Self::J => &[KEY_J],
            Self::K => &[KEY_K],
            Self::L => &[KEY_L],
            Self::M => &[KEY_M],
            Self::N => &[KEY_N],
            Self::O => &[KEY_O],
            Self::P => &[KEY_P],
            Self::Q => &[KEY_Q],
            Self::R => &[KEY_R],
            Self::S => &[KEY_S],
            Self::T => &[KEY_T],
            Self::U => &[KEY_U],
            Self::V => &[KEY_V],
            Self::W => &[KEY_W],
            Self::X => &[KEY_X],
            Self::Y => &[KEY_Y],
            Self::Z => &[KEY_Z],
            Self::LeftBracket => &[KEY_LEFT_BRACKET],
            Self::Backslash => &[KEY_BACKSLASH],
            Self::RightBracket => &[KEY_RIGHT_BRACKET],
            Self::Grave => &[KEY_GRAVE],
            Self::Space => &[KEY_SPACE],
            Self::Escape => &[KEY_ESCAPE],
            Self::Enter => &[KEY_ENTER, KEY_KP_ENTER],
            Self::Tab => &[KEY_TAB],
            Self::Backspace => &[KEY_BACKSPACE],
            Self::Insert => &[KEY_INSERT],
            Self::Delete => &[KEY_DELETE],
            Self::Right => &[KEY_RIGHT],
            Self::Left => &[KEY_LEFT],
            Self::Down => &[KEY_DOWN],
            Self::Up => &[KEY_UP],
            Self::PageUp => &[KEY_PAGE_UP],
            Self::PageDown => &[KEY_PAGE_DOWN],
            Self::Home => &[KEY_HOME],
            Self::End => &[KEY_END],
            Self::CapsLock => &[KEY_CAPS_LOCK],
            Self::ScrollLock => &[KEY_SCROLL_LOCK],
            Self::NumLock => &[KEY_NUM_LOCK],
            Self::PrintScreen => &[KEY_PRINT_SCREEN],
            Self::Pause => &[KEY_PAUSE],
            Self::F1 => &[KEY_F1],
            Self::F2 => &[KEY_F2],
            Self::F3 => &[KEY_F3],
            Self::F4 => &[KEY_F4],
            Self::F5 => &[KEY_F5],
            Self::F6 => &[KEY_F6],
            Self::F7 => &[KEY_F7],
            Self::F8 => &[KEY_F8],
            Self::F9 => &[KEY_F9],
            Self::F10 => &[KEY_F10],
            Self::F11 => &[KEY_F11],
            Self::F12 => &[KEY_F12],
            Self::Shift => &[KEY_LEFT_SHIFT, KEY_RIGHT_SHIFT],
            Self::Control => &[KEY_LEFT_CONTROL, KEY_RIGHT_CONTROL],
            Self::Alt => &[KEY_LEFT_ALT, KEY_RIGHT_ALT],
            Self::Super => &[KEY_LEFT_SUPER, KEY_RIGHT_SUPER],
            Self::Back => &[KEY_BACK],
            Self::Menu => &[KEY_MENU, KEY_KB_MENU],
            _ => &[],
        }
    }

    fn map<F, G, T>(self, f: F, g: G) -> InputMap<F, G>
    where
        F: FnMut(MouseButton) -> T,
        G: FnMut(KeyboardKey) -> T,
    {
        std::iter::chain(
            self.mouse_buttons().iter().copied().map(f),
            self.keys().iter().copied().map(g),
        )
    }

    fn is_any(
        self,
        rl: &RaylibHandle,
        f: fn(&RaylibHandle, MouseButton) -> bool,
        g: fn(&RaylibHandle, KeyboardKey) -> bool,
    ) -> bool {
        self.map(|x| f(rl, x), |x| g(rl, x))
            .any(std::convert::identity)
    }

    fn is_all(
        self,
        rl: &RaylibHandle,
        f: fn(&RaylibHandle, MouseButton) -> bool,
        g: fn(&RaylibHandle, KeyboardKey) -> bool,
    ) -> bool {
        self.map(|x| f(rl, x), |x| g(rl, x))
            .all(std::convert::identity)
    }

    /// At least one alias was pressed
    pub fn is_pressed(self, rl: &RaylibHandle) -> bool {
        self.is_any(
            rl,
            RaylibHandle::is_mouse_button_pressed,
            RaylibHandle::is_key_pressed,
        )
    }

    /// At least one alias was released
    pub fn is_any_released(self, rl: &RaylibHandle) -> bool {
        self.is_any(
            rl,
            RaylibHandle::is_mouse_button_released,
            RaylibHandle::is_key_released,
        )
    }

    /// 1. At least one alias was released
    /// 2. Every alias is up (released registers as up)
    pub fn is_all_released(self, rl: &RaylibHandle) -> bool {
        self.is_any_released(rl) && self.is_up(rl)
    }

    /// At least one alias is down
    pub fn is_down(self, rl: &RaylibHandle) -> bool {
        self.is_any(
            rl,
            RaylibHandle::is_mouse_button_down,
            RaylibHandle::is_key_down,
        )
    }

    /// Every alias is up
    pub fn is_up(self, rl: &RaylibHandle) -> bool {
        self.is_all(
            rl,
            RaylibHandle::is_mouse_button_up,
            RaylibHandle::is_key_up,
        )
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Apostrophe => "'",
            Self::Comma => ",",
            Self::Minus => "-",
            Self::Period => ".",
            Self::Slash => "/",
            Self::Num0 => "0",
            Self::Num1 => "1",
            Self::Num2 => "2",
            Self::Num3 => "3",
            Self::Num4 => "4",
            Self::Num5 => "5",
            Self::Num6 => "6",
            Self::Num7 => "7",
            Self::Num8 => "8",
            Self::Num9 => "9",
            Self::Semicolon => ";",
            Self::Equal => "=",
            Self::A => "a",
            Self::B => "b",
            Self::C => "c",
            Self::D => "d",
            Self::E => "e",
            Self::F => "f",
            Self::G => "g",
            Self::H => "h",
            Self::I => "i",
            Self::J => "j",
            Self::K => "k",
            Self::L => "l",
            Self::M => "m",
            Self::N => "n",
            Self::O => "o",
            Self::P => "p",
            Self::Q => "q",
            Self::R => "r",
            Self::S => "s",
            Self::T => "t",
            Self::U => "u",
            Self::V => "v",
            Self::W => "w",
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
            Self::LeftBracket => "[",
            Self::Backslash => "\\",
            Self::RightBracket => "]",
            Self::Grave => "`",
            Self::Space => "space",
            Self::Escape => "escape",
            Self::Enter => "enter",
            Self::Tab => "tab",
            Self::Backspace => "backspace",
            Self::Insert => "insert",
            Self::Delete => "delete",
            Self::Right => "right",
            Self::Left => "left",
            Self::Down => "down",
            Self::Up => "up",
            Self::PageUp => "page up",
            Self::PageDown => "page down",
            Self::Home => "home",
            Self::End => "end",
            Self::CapsLock => "caps lock",
            Self::ScrollLock => "scroll lock",
            Self::NumLock => "num lock",
            Self::PrintScreen => "print screen",
            Self::Pause => "pause",
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::F3 => "F3",
            Self::F4 => "F4",
            Self::F5 => "F5",
            Self::F6 => "F6",
            Self::F7 => "F7",
            Self::F8 => "F8",
            Self::F9 => "F9",
            Self::F10 => "F10",
            Self::F11 => "F11",
            Self::F12 => "F12",
            Self::Shift => "shift",
            Self::Control => "ctrl",
            Self::Alt => "alt",
            Self::Super => "super", // i don't know what to call this
            Self::Back => "back",
            Self::Menu => "menu",
            Self::MouseLeft => "mouse left",
            Self::MouseRight => "mouse right",
            Self::MouseMiddle => "mouse middle",
        }
    }
}

impl std::fmt::Display for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
