use juan_span::{Interner, Symbol};

macro_rules! define_keywords {
    (
        $(
            $kind:ident {
                $($name:ident => $text:literal),* $(,)?
            }
        )*
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum KeywordKind {
            $($kind,)*
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Keyword {
            $($($name,)*)*
        }

        impl Keyword {
            pub const COUNT: usize = [$($($text,)*)*].len();

            pub const ALL: [Self; Self::COUNT] = [
                $($(Self::$name,)*)*
            ];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $($(Self::$name => $text,)*)*
                }
            }

            pub const fn kind(self) -> KeywordKind {
                match self {
                    $($(Self::$name => KeywordKind::$kind,)*)*
                }
            }
        }

        pub struct Keywords {
            symbols: [Symbol; Keyword::COUNT],
        }

        impl Keywords {
            pub fn new(interner: &mut Interner) -> Self {
                Self {
                    symbols: [
                        $($(interner.intern_static($text),)*)*
                    ],
                }
            }

            pub fn symbol(&self, keyword: Keyword) -> Symbol {
                self.symbols[keyword as usize]
            }

            pub fn lookup(&self, symbol: Symbol) -> Option<Keyword> {
                self.symbols
                    .iter()
                    .position(|&s| s == symbol)
                    .map(|index| Keyword::ALL[index])
            }
        }
    };
}

define_keywords! {
    Strict {
        Module => "module",
        Import => "import",
        Fn => "fn",
        If => "if",
        Else => "else",
        Let => "let",
        True => "true",
        False => "false"
    }

    Reserved {
        Mut => "mut",
    }

    Contextual {

    }
}

impl Keywords {
    pub fn bool_value(&self, symbol: Symbol) -> Option<bool> {
        if symbol == self.symbol(Keyword::True) {
            Some(true)
        } else if symbol == self.symbol(Keyword::False) {
            Some(false)
        } else {
            None
        }
    }
}
