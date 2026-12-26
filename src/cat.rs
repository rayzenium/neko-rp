use crate::config::PetKind;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatMood {
    Idle,
    WatchingLeft,
    WatchingCenter,
    WatchingRight,
    Thinking,
    Happy,
    Sleepy,
}

impl CatMood {
    pub const ALL: &'static [CatMood] = &[
        CatMood::Idle,
        CatMood::WatchingLeft,
        CatMood::WatchingCenter,
        CatMood::WatchingRight,
        CatMood::Thinking,
        CatMood::Happy,
        CatMood::Sleepy,
    ];

    pub fn from_input(
        input_len: usize,
        cursor_col: usize,
        is_generating: bool,
        tick: u64,
        last_active_tick: u64,
        just_replied_ticks: u64,
    ) -> Self {
        if is_generating {
            return CatMood::Thinking;
        }
        if just_replied_ticks > 0 {
            return CatMood::Happy;
        }
        if input_len > 0 {
            let ratio = (cursor_col as f32) / (input_len.max(1) as f32);
            if ratio < 0.33 {
                return CatMood::WatchingLeft;
            } else if ratio < 0.67 {
                return CatMood::WatchingCenter;
            } else {
                return CatMood::WatchingRight;
            }
        }
        if tick.saturating_sub(last_active_tick) > 220 {
            return CatMood::Sleepy;
        }
        CatMood::Idle
    }

    pub fn lines_for(self, pet: PetKind, tick: u64) -> [&'static str; 3] {
        let blink = (tick % 34 == 0) || (tick % 34 == 1);
        match pet {
            PetKind::Cat => match self {
                CatMood::Idle => {
                    if blink {
                        ["  /\\_/\\  ", " ( -.- ) ", "  > ^ <  "]
                    } else {
                        ["  /\\_/\\  ", " ( o.o ) ", "  > ^ <  "]
                    }
                }
                CatMood::WatchingLeft => ["  /\\_/\\  ", " ( <.< ) ", "  > ^ <  "],
                CatMood::WatchingCenter => ["  /\\_/\\  ", " ( •.• ) ", "  > ^ <  "],
                CatMood::WatchingRight => ["  /\\_/\\  ", " ( >.> ) ", "  > ^ <  "],
                CatMood::Thinking => match (tick / 4) % 4 {
                    0 => ["  /\\_/\\  ", " ( o.O ) ", "  > ~ < ?"],
                    1 => ["  /\\_/\\  ", " ( O.o ) ", "  > ~ < ."],
                    2 => ["  /\\_/\\  ", " ( o.o ) ", "  > - <  "],
                    _ => ["  /\\_/\\  ", " ( 0.0 ) ", "  > ~ < !"],
                },
                CatMood::Happy => ["  /\\_/\\  ", " ( ^w^ ) ", "  > ♥ <  "],
                CatMood::Sleepy => {
                    if (tick / 12) % 2 == 0 {
                        ["  /\\_/\\ z", " ( -.- ) ", "  > ~ <  "]
                    } else {
                        ["  /\\_/\\ Z", " ( u.u ) ", "  > ~ <  "]
                    }
                }
            },
            PetKind::Bunny => match self {
                CatMood::Idle => {
                    if blink {
                        [" (\\__/)  ", " ( -.-)  ", " / > <\\  "]
                    } else {
                        [" (\\__/)  ", " ( o.o)  ", " / > <\\  "]
                    }
                }
                CatMood::WatchingLeft => [" (\\__/)  ", " ( <.<)  ", " / > <\\  "],
                CatMood::WatchingCenter => [" (\\__/)  ", " ( •.•)  ", " / > <\\  "],
                CatMood::WatchingRight => [" (\\__/)  ", " ( >.>)  ", " / > <\\  "],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [" (\\__/) ?", " ( o.O)  ", " / >o<\\  "],
                    _ => [" (\\__/) .", " ( O.o)  ", " / >o<\\  "],
                },
                CatMood::Happy => [" (\\__/)  ", " ( ^w^)  ", " / >♥<\\  "],
                CatMood::Sleepy => [" (\\__/) z", " ( u.u)  ", " / >-<\\  "],
            },
            PetKind::Fox => match self {
                CatMood::Idle => {
                    if blink {
                        [" /\\  /\\  ", "( -ω- )  ", "  \\\"/ ~  "]
                    } else {
                        [" /\\  /\\  ", "( oωo )  ", "  \\\"/ ~  "]
                    }
                }
                CatMood::WatchingLeft => [" /\\  /\\  ", "( <ω< )  ", "  \\\"/ ~  "],
                CatMood::WatchingCenter => [" /\\  /\\  ", "( •ω• )  ", "  \\\"/ ~  "],
                CatMood::WatchingRight => [" /\\  /\\  ", "( >ω> )  ", "  \\\"/ ~  "],
                CatMood::Thinking => [" /\\  /\\ ?", "( oωO )  ", "  \\\"/ ≈  "],
                CatMood::Happy => [" /\\  /\\  ", "( ^ω^ )  ", "  \\\"/ ♥  "],
                CatMood::Sleepy => [" /\\  /\\ z", "( -ω- )  ", "  \\\"/ _  "],
            },
            PetKind::Frog => match self {
                CatMood::Idle => {
                    if blink {
                        ["  (-)(-) ", " ( ____ )", "  `----' "]
                    } else {
                        ["  (o)(o) ", " ( ____ )", "  `----' "]
                    }
                }
                CatMood::WatchingLeft => ["  (<)(<) ", " ( ____ )", "  `----' "],
                CatMood::WatchingCenter => ["  (•)(•) ", " ( ____ )", "  `----' "],
                CatMood::WatchingRight => ["  (>)(>) ", " ( ____ )", "  `----' "],
                CatMood::Thinking => ["  (o)(O)?", " (  --  )", "  `----' "],
                CatMood::Happy => ["  (^)(^) ", " (  ♥   )", "  `----' "],
                CatMood::Sleepy => ["  (u)(u)z", " (  __  )", "  `----' "],
            },
            PetKind::Owl => match self {
                CatMood::Idle => {
                    if blink {
                        ["  ,___,  ", "  (-.-)  ", "  /)__)  "]
                    } else {
                        ["  ,___,  ", "  (O,O)  ", "  /)__)  "]
                    }
                }
                CatMood::WatchingLeft => ["  ,___,  ", "  (<,<)  ", "  /)__)  "],
                CatMood::WatchingCenter => ["  ,___,  ", "  (•,•)  ", "  /)__)  "],
                CatMood::WatchingRight => ["  ,___,  ", "  (>,>)  ", "  /)__)  "],
                CatMood::Thinking => ["  ,___, ?", "  (O,o)  ", "  /)__)  "],
                CatMood::Happy => ["  ,___,  ", "  (^,^)  ", "  /)♥_)  "],
                CatMood::Sleepy => ["  ,___, z", "  (-,-)  ", "  /)__)  "],
            },
            PetKind::Ghost => match self {
                CatMood::Idle => {
                    if blink {
                        ["  .---.  ", " ( -.- ) ", "  ^ ^ ^  "]
                    } else {
                        ["  .---.  ", " ( o.o ) ", "  ^ ^ ^  "]
                    }
                }
                CatMood::WatchingLeft => ["  .---.  ", " ( <.< ) ", "  ^ ^ ^  "],
                CatMood::WatchingCenter => ["  .---.  ", " ( •.• ) ", "  ^ ^ ^  "],
                CatMood::WatchingRight => ["  .---.  ", " ( >.> ) ", "  ^ ^ ^  "],
                CatMood::Thinking => ["  .---. ?", " ( o.O ) ", "  ~ ~ ~  "],
                CatMood::Happy => ["  .---.  ", " ( ^o^ ) ", "  ^ ♥ ^  "],
                CatMood::Sleepy => ["  .---. z", " ( u.u ) ", "  ~ ~ ~  "],
            },
            PetKind::Shiba => match self {
                CatMood::Idle => {
                    if blink {
                        ["  ∩___∩  ", " ( -ᴥ- ) ", "  ∪   ∪  "]
                    } else {
                        ["  ∩___∩  ", " ( oᴥo ) ", "  ∪   ∪  "]
                    }
                }
                CatMood::WatchingLeft => ["  ∩___∩  ", " ( <ᴥ< ) ", "  ∪   ∪  "],
                CatMood::WatchingCenter => ["  ∩___∩  ", " ( •ᴥ• ) ", "  ∪   ∪  "],
                CatMood::WatchingRight => ["  ∩___∩  ", " ( >ᴥ> ) ", "  ∪   ∪  "],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => ["  ∩___∩ ?", " ( oᴥO ) ", "  ∪ ≈ ∪  "],
                    _ => ["  ∩___∩ .", " ( Oᴥo ) ", "  ∪ ≈ ∪  "],
                },
                CatMood::Happy => ["  ∩___∩  ", " ( ^ᴥ^ ) ", "  ∪ ♥ ∪  "],
                CatMood::Sleepy => {
                    if (tick / 12) % 2 == 0 {
                        ["  ∩___∩ z", " ( uᴥu ) ", "  ∪ _ ∪  "]
                    } else {
                        ["  ∩___∩ Z", " ( -ᴥ- ) ", "  ∪ _ ∪  "]
                    }
                }
            },
            PetKind::Axolotl => match self {
                CatMood::Idle => {
                    if blink {
                        [" >=(_)=< ", " =( -.- )=", "   \\_/   "]
                    } else {
                        [" >=(_)=< ", " =( o.o )=", "   \\_/   "]
                    }
                }
                CatMood::WatchingLeft => [" >=(_)=< ", " =( <.< )=", "   \\_/   "],
                CatMood::WatchingCenter => [" >=(_)=< ", " =( •.• )=", "   \\_/   "],
                CatMood::WatchingRight => [" >=(_)=< ", " =( >.> )=", "   \\_/   "],
                CatMood::Thinking => [" >=(_)=<?", " =( o.O )=", "   \\~/   "],
                CatMood::Happy => [" >=(_)=< ", " =( ^w^ )=", "   \\♥/   "],
                CatMood::Sleepy => [" >=(_)=<z", " =( u.u )=", "   \\_/   "],
            },
            PetKind::Penguin => match self {
                CatMood::Idle => {
                    if blink {
                        ["   ___   ", "  (-v-)  ", "  /___\\  "]
                    } else {
                        ["   ___   ", "  (ovo)  ", "  /___\\  "]
                    }
                }
                CatMood::WatchingLeft => ["   ___   ", "  (<v<)  ", "  /___\\  "],
                CatMood::WatchingCenter => ["   ___   ", "  (•v•)  ", "  /___\\  "],
                CatMood::WatchingRight => ["   ___   ", "  (>v>)  ", "  /___\\  "],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => ["   ___  ?", "  (ovO)  ", "  /___\\  "],
                    _ => ["   ___  .", "  (Ovo)  ", "  /___\\  "],
                },
                CatMood::Happy => ["   ___   ", "  (^v^)  ", "  /♥_♥\\  "],
                CatMood::Sleepy => ["   ___  z", "  (uvu)  ", "  /___\\  "],
            },
            PetKind::Bat => match self {
                CatMood::Idle => {
                    if blink {
                        [" ^/\\_/\\^ ", " <( -.- )>", "   \" \"   "]
                    } else {
                        [" ^/\\_/\\^ ", " <( o.o )>", "   \" \"   "]
                    }
                }
                CatMood::WatchingLeft => [" ^/\\_/\\^ ", " <( <.< )>", "   \" \"   "],
                CatMood::WatchingCenter => [" ^/\\_/\\^ ", " <( •.• )>", "   \" \"   "],
                CatMood::WatchingRight => [" ^/\\_/\\^ ", " <( >.> )>", "   \" \"   "],
                CatMood::Thinking => [" ^/\\_/\\^?", " <( o.O )>", "   ~ ~   "],
                CatMood::Happy => [" ^/\\_/\\^ ", " <( ^w^ )>", "   ♥ ♥   "],
                CatMood::Sleepy => [" ^/\\_/\\^z", " <( u.u )>", "   \" \"   "],
            },
            PetKind::Dragon => match self {
                CatMood::Idle => {
                    if blink {
                        [" /\\   /\\ ", " (-.-;)  ", "  >~~~<  "]
                    } else {
                        [" /\\   /\\ ", " (ò.ó )  ", "  >~~~<  "]
                    }
                }
                CatMood::WatchingLeft => [" /\\   /\\ ", " (<.< )  ", "  >~~~<  "],
                CatMood::WatchingCenter => [" /\\   /\\ ", " (•.• )  ", "  >~~~<  "],
                CatMood::WatchingRight => [" /\\   /\\ ", " (>.> )  ", "  >~~~<  "],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [" /\\   /\\?", " (o.O )  ", "  >~°~<  "],
                    _ => [" /\\   /\\.", " (O.o )  ", "  >°~°<  "],
                },
                CatMood::Happy => [" /\\   /\\ ", " (^w^ )  ", "  >♥*♥<  "],
                CatMood::Sleepy => [" /\\   /\\z", " (-.- )  ", "  >___<  "],
            },
            PetKind::Slime => match self {
                CatMood::Idle => {
                    if blink {
                        ["  .~~~.  ", " ( - - ) ", " `-----' "]
                    } else {
                        ["  .~~~.  ", " ( o o ) ", " `-----' "]
                    }
                }
                CatMood::WatchingLeft => ["  .~~~.  ", " ( < < ) ", " `-----' "],
                CatMood::WatchingCenter => ["  .~~~.  ", " ( • • ) ", " `-----' "],
                CatMood::WatchingRight => ["  .~~~.  ", " ( > > ) ", " `-----' "],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => ["  .~?~.  ", " ( o O ) ", " `~~~~~' "],
                    _ => ["  .~.~.  ", " ( O o ) ", " `-----' "],
                },
                CatMood::Happy => ["  .~~~.  ", " ( ^ ♥ ^)", " `-----' "],
                CatMood::Sleepy => ["  .___. z", " ( u u ) ", " `-----' "],
            },
            PetKind::Duck => match self {
                CatMood::Idle => {
                    if blink {
                        ["   __    ", "  (- )>  ", " /____\\  "]
                    } else {
                        ["   __    ", "  (o )>  ", " /____\\  "]
                    }
                }
                CatMood::WatchingLeft => ["   __    ", " <( <)   ", " /____\\  "],
                CatMood::WatchingCenter => ["   __    ", "  (• )>  ", " /____\\  "],
                CatMood::WatchingRight => ["   __    ", "  ( >)>  ", " /____\\  "],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => ["   __   ?", "  (O )>  ", " /~~~~\\  "],
                    _ => ["   __   .", "  (o )>  ", " /____\\  "],
                },
                CatMood::Happy => ["   __  ♪ ", "  (^ )>  ", " /_♥__\\  "],
                CatMood::Sleepy => ["   __   z", "  (u )>  ", " /____\\  "],
            },
            PetKind::Hamster => match self {
                CatMood::Idle => {
                    if blink {
                        ["  () ()  ", " (-ᴥ-  ) ", "  c___c  "]
                    } else {
                        ["  () ()  ", " (oᴥo  ) ", "  c___c  "]
                    }
                }
                CatMood::WatchingLeft => ["  () ()  ", " (<ᴥ<  ) ", "  c___c  "],
                CatMood::WatchingCenter => ["  () ()  ", " (•ᴥ•  ) ", "  c___c  "],
                CatMood::WatchingRight => ["  () ()  ", " (>ᴥ>  ) ", "  c___c  "],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => ["  () () ?", " (oᴥO  ) ", "  c~~~c  "],
                    _ => ["  () () .", " (Oᴥo  ) ", "  c___c  "],
                },
                CatMood::Happy => ["  () ()  ", " (^ᴥ^  ) ", "  c♥_♥c  "],
                CatMood::Sleepy => ["  () () z", " (uᴥu  ) ", "  c___c  "],
            },
            PetKind::Capybara => match self {
                CatMood::Idle => {
                    if blink {
                        ["  ∩___∩  ", " ( -.- ) ", "  U___U  "]
                    } else {
                        ["  ∩___∩  ", " ( -_- ) ", "  U___U  "]
                    }
                }
                CatMood::WatchingLeft => ["  ∩___∩  ", " ( <_< ) ", "  U___U  "],
                CatMood::WatchingCenter => ["  ∩___∩  ", " ( •_• ) ", "  U___U  "],
                CatMood::WatchingRight => ["  ∩___∩  ", " ( >_> ) ", "  U___U  "],
                CatMood::Thinking => ["  ∩___∩ ?", " ( -_o ) ", "  U≈≈≈U  "],
                CatMood::Happy => ["  ∩___∩  ", " ( ^-^ ) ", "  U♥_♥U  "],
                CatMood::Sleepy => ["  ∩___∩ z", " ( u_u ) ", "  U___U  "],
            },
            PetKind::RedPanda => match self {
                CatMood::Idle => {
                    if blink {
                        [" /\\___/\\ ", " (-ᴥ-  )~", "  (\")(\") "]
                    } else {
                        [" /\\___/\\ ", " (oᴥo  )~", "  (\")(\") "]
                    }
                }
                CatMood::WatchingLeft => [" /\\___/\\ ", " (<ᴥ<  )~", "  (\")(\") "],
                CatMood::WatchingCenter => [" /\\___/\\ ", " (•ᴥ•  )~", "  (\")(\") "],
                CatMood::WatchingRight => [" /\\___/\\ ", " (>ᴥ>  )~", "  (\")(\") "],
                CatMood::Thinking => [" /\\___/\\?", " (oᴥO  )≈", "  (\")(\") "],
                CatMood::Happy => [" /\\___/\\ ", " (^ᴥ^  )♥", "  (\")(\") "],
                CatMood::Sleepy => [" /\\___/\\z", " (uᴥu  )_", "  (\")(\") "],
            },
            PetKind::Jellyfish => match self {
                CatMood::Idle => {
                    if blink {
                        ["  .---.  ", " ( -.- ) ", "  )~(~(  "]
                    } else {
                        ["  .---.  ", " ( o.o ) ", "  )~(~(  "]
                    }
                }
                CatMood::WatchingLeft => ["  .---.  ", " ( <.< ) ", "  )~(~(  "],
                CatMood::WatchingCenter => ["  .---.  ", " ( •.• ) ", "  )~(~(  "],
                CatMood::WatchingRight => ["  .---.  ", " ( >.> ) ", "  )~(~(  "],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => ["  .---. ?", " ( o.O ) ", "  (~)~)  "],
                    _ => ["  .---. .", " ( O.o ) ", "  )~(~(  "],
                },
                CatMood::Happy => ["  .---.  ", " ( ^w^ ) ", "  ♥~♥~♥  "],
                CatMood::Sleepy => ["  .---. z", " ( u.u ) ", "  ~ ~ ~  "],
            },
            PetKind::Boba => match self {
                CatMood::Idle => {
                    if blink {
                        ["  __|__  ", " | -.- | ", " |o•o•o| "]
                    } else {
                        ["  __|__  ", " | o.o | ", " |o•o•o| "]
                    }
                }
                CatMood::WatchingLeft => ["  __|__  ", " | <.< | ", " |o•o•o| "],
                CatMood::WatchingCenter => ["  __|__  ", " | •.• | ", " |o•o•o| "],
                CatMood::WatchingRight => ["  __|__  ", " | >.> | ", " |o•o•o| "],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => ["  __|__ ?", " | o.O | ", " |•o•o•| "],
                    _ => ["  __|__ .", " | O.o | ", " |o•o•o| "],
                },
                CatMood::Happy => ["  __|__  ", " | ^w^ | ", " |♥•♥•♥| "],
                CatMood::Sleepy => ["  __|__ z", " | u.u | ", " |o•o•o| "],
            },
            PetKind::Corgi => match self {
                CatMood::Idle => {
                    if blink {
                        [r#" /\___/\ "#, r#" ( -ᴥ- ) "#, r#"  u   u  "#]
                    } else {
                        [r#" /\___/\ "#, r#" ( oᴥo ) "#, r#"  u   u  "#]
                    }
                }
                CatMood::WatchingLeft => [r#" /\___/\ "#, r#" ( <ᴥ< ) "#, r#"  u   u  "#],
                CatMood::WatchingCenter => [r#" /\___/\ "#, r#" ( •ᴥ• ) "#, r#"  u   u  "#],
                CatMood::WatchingRight => [r#" /\___/\ "#, r#" ( >ᴥ> ) "#, r#"  u   u  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" /\___/\?"#, r#" ( oᴥO ) "#, r#"  u ≈ u  "#],
                    _ => [r#" /\___/\."#, r#" ( Oᴥo ) "#, r#"  u   u  "#],
                },
                CatMood::Happy => [r#" /\___/\ "#, r#" ( ^ᴥ^ ) "#, r#"  u ♥ u  "#],
                CatMood::Sleepy => [r#" /\___/\z"#, r#" ( uᴥu ) "#, r#"  u _ u  "#],
            },
            PetKind::Seal => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  .---.  "#, r#" ( -.- ) "#, r#" (_____)~"#]
                    } else {
                        [r#"  .---.  "#, r#" ( o.o ) "#, r#" (_____)~"#]
                    }
                }
                CatMood::WatchingLeft => [r#"  .---.  "#, r#" ( <.< ) "#, r#" (_____)~"#],
                CatMood::WatchingCenter => [r#"  .---.  "#, r#" ( •.• ) "#, r#" (_____)~"#],
                CatMood::WatchingRight => [r#"  .---.  "#, r#" ( >.> ) "#, r#" (_____)~"#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  .---. ?"#, r#" ( o.O ) "#, r#" (_____)≈"#],
                    _ => [r#"  .---. ."#, r#" ( O.o ) "#, r#" (_____)~"#],
                },
                CatMood::Happy => [r#"  .---.  "#, r#" ( ^w^ ) "#, r#" (__♥__)~"#],
                CatMood::Sleepy => [r#"  .---. z"#, r#" ( u.u ) "#, r#" (_____)_"#],
            },
            PetKind::Hedgehog => match self {
                CatMood::Idle => {
                    if blink {
                        [r#" /\/\/\  "#, r#" (-.-  ) "#, r#"  " """  "#]
                    } else {
                        [r#" /\/\/\  "#, r#" (o.o  ) "#, r#"  " """  "#]
                    }
                }
                CatMood::WatchingLeft => [r#" /\/\/\  "#, r#" (<.<  ) "#, r#"  " """  "#],
                CatMood::WatchingCenter => [r#" /\/\/\  "#, r#" (•.•  ) "#, r#"  " """  "#],
                CatMood::WatchingRight => [r#" /\/\/\  "#, r#" (>.>  ) "#, r#"  " """  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" /\/\/\ ?"#, r#" (o.O  ) "#, r#"  ~ ~~~  "#],
                    _ => [r#" /\/\/\ ."#, r#" (O.o  ) "#, r#"  " """  "#],
                },
                CatMood::Happy => [r#" /\/\/\  "#, r#" (^w^  ) "#, r#"  ♥ ♥ ♥  "#],
                CatMood::Sleepy => [r#" /\/\/\ z"#, r#" (u.u  ) "#, r#"  _ ___  "#],
            },
            PetKind::Koala => match self {
                CatMood::Idle => {
                    if blink {
                        [r#" @(-.-)@ "#, r#"  (   )  "#, r#"  "   "  "#]
                    } else {
                        [r#" @(o.o)@ "#, r#"  (   )  "#, r#"  "   "  "#]
                    }
                }
                CatMood::WatchingLeft => [r#" @(<.<)@ "#, r#"  (   )  "#, r#"  "   "  "#],
                CatMood::WatchingCenter => [r#" @(•.•)@ "#, r#"  (   )  "#, r#"  "   "  "#],
                CatMood::WatchingRight => [r#" @(>.>)@ "#, r#"  (   )  "#, r#"  "   "  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" @(o.O)@?"#, r#"  ( ~ )  "#, r#"  "   "  "#],
                    _ => [r#" @(O.o)@."#, r#"  (   )  "#, r#"  "   "  "#],
                },
                CatMood::Happy => [r#" @(^w^)@ "#, r#"  ( ♥ )  "#, r#"  "   "  "#],
                CatMood::Sleepy => [r#" @(u.u)@z"#, r#"  ( _ )  "#, r#"  "   "  "#],
            },
            PetKind::Cardinal => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"   /^\   "#, r#"  (->-)  "#, r#"  /___\  "#]
                    } else {
                        [r#"   /^\   "#, r#"  (o>o)  "#, r#"  /___\  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"   /^\   "#, r#"  (<> )  "#, r#"  /___\  "#],
                CatMood::WatchingCenter => [r#"   /^\   "#, r#"  (•> )  "#, r#"  /___\  "#],
                CatMood::WatchingRight => [r#"   /^\   "#, r#"  ( >>)  "#, r#"  /___\  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"   /^\  ?"#, r#"  (o>O)  "#, r#"  /~~~\  "#],
                    _ => [r#"   /^\  ♪"#, r#"  (O>o)  "#, r#"  /___\  "#],
                },
                CatMood::Happy => [r#"   /^\  ♪"#, r#"  (^>^)  "#, r#"  /♥_♥\  "#],
                CatMood::Sleepy => [r#"   /^\  z"#, r#"  (u>u)  "#, r#"  /___\  "#],
            },
            PetKind::Otter => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  o___o  "#, r#" ( -ᴥ- ) "#, r#"  )~~~(  "#]
                    } else {
                        [r#"  o___o  "#, r#" ( oᴥo ) "#, r#"  )~~~(  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  o___o  "#, r#" ( <ᴥ< ) "#, r#"  )~~~(  "#],
                CatMood::WatchingCenter => [r#"  o___o  "#, r#" ( •ᴥ• ) "#, r#"  )~~~(  "#],
                CatMood::WatchingRight => [r#"  o___o  "#, r#" ( >ᴥ> ) "#, r#"  )~~~(  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  o___o ?"#, r#" ( oᴥO ) "#, r#"  )≈≈≈(  "#],
                    _ => [r#"  o___o ."#, r#" ( Oᴥo ) "#, r#"  )~~~(  "#],
                },
                CatMood::Happy => [r#"  o___o  "#, r#" ( ^ᴥ^ ) "#, r#"  )♥_♥(  "#],
                CatMood::Sleepy => [r#"  o___o z"#, r#" ( uᴥu ) "#, r#"  )___(  "#],
            },
            PetKind::Phoenix => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  \^|^/  "#, r#"  (->-)  "#, r#"  ~\~/~  "#]
                    } else {
                        [r#"  \^|^/  "#, r#"  (ò>ó)  "#, r#"  ~\~/~  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  \^|^/  "#, r#"  (<><)  "#, r#"  ~\~/~  "#],
                CatMood::WatchingCenter => [r#"  \^|^/  "#, r#"  (•>•)  "#, r#"  ~\~/~  "#],
                CatMood::WatchingRight => [r#"  \^|^/  "#, r#"  (>> )  "#, r#"  ~\~/~  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  \^|^/ ?"#, r#"  (o>O)  "#, r#"  *\~/*  "#],
                    _ => [r#"  \^|^/ ."#, r#"  (O>o)  "#, r#"  ~\~/~  "#],
                },
                CatMood::Happy => [r#"  *\|/*  "#, r#"  (^>^)  "#, r#"  ~♥~♥~  "#],
                CatMood::Sleepy => [r#"  \^|^/ z"#, r#"  (u>u)  "#, r#"  _\~/_  "#],
            },
            PetKind::Unicorn => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"   ^/\   "#, r#"  (-.-)✧ "#, r#"  /___\  "#]
                    } else {
                        [r#"   ^/\   "#, r#"  (o.o)✧ "#, r#"  /___\  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"   ^/\   "#, r#"  (<.<)✧ "#, r#"  /___\  "#],
                CatMood::WatchingCenter => [r#"   ^/\   "#, r#"  (•.•)✧ "#, r#"  /___\  "#],
                CatMood::WatchingRight => [r#"   ^/\   "#, r#"  (>.>)✧ "#, r#"  /___\  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"   ^/\  ?"#, r#"  (o.O)✧ "#, r#"  /~~~\  "#],
                    _ => [r#"   ^/\  ."#, r#"  (O.o)* "#, r#"  /___\  "#],
                },
                CatMood::Happy => [r#"   ^/\  ✧"#, r#"  (^w^)♥ "#, r#"  /___\  "#],
                CatMood::Sleepy => [r#"   ^/\  z"#, r#"  (u.u)  "#, r#"  /___\  "#],
            },
            PetKind::Mimic => match self {
                CatMood::Idle => {
                    if blink {
                        [r#" .=====. "#, r#" |-===-| "#, r#" |_____| "#]
                    } else {
                        [r#" .=====. "#, r#" |o===o| "#, r#" |_____| "#]
                    }
                }
                CatMood::WatchingLeft => [r#" .=====. "#, r#" |<===<| "#, r#" |_____| "#],
                CatMood::WatchingCenter => [r#" .=====. "#, r#" |•===•| "#, r#" |_____| "#],
                CatMood::WatchingRight => [r#" .=====. "#, r#" |>===>| "#, r#" |_____| "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" .==?==. "#, r#" |o=w=O| "#, r#" |_____| "#],
                    _ => [r#" .=====. "#, r#" |O=v=o| "#, r#" |_____| "#],
                },
                CatMood::Happy => [r#" .=====. "#, r#" |^♥w♥^| "#, r#" |_____| "#],
                CatMood::Sleepy => [r#" .=====.z"#, r#" |u===u| "#, r#" |_____| "#],
            },
            PetKind::Mushroom => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  .o*o.  "#, r#" (_____) "#, r#"  |-.-|  "#]
                    } else {
                        [r#"  .o*o.  "#, r#" (_____) "#, r#"  |o.o|  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  .o*o.  "#, r#" (_____) "#, r#"  |<.<|  "#],
                CatMood::WatchingCenter => [r#"  .o*o.  "#, r#" (_____) "#, r#"  |•.•|  "#],
                CatMood::WatchingRight => [r#"  .o*o.  "#, r#" (_____) "#, r#"  |>.>|  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  .o*o. ?"#, r#" (_____) "#, r#"  |o.O|  "#],
                    _ => [r#"  .o*o. ."#, r#" (_____) "#, r#"  |O.o|  "#],
                },
                CatMood::Happy => [r#"  .o*o.  "#, r#" (_____) "#, r#"  |^♥^|  "#],
                CatMood::Sleepy => [r#"  .o*o. z"#, r#" (_____) "#, r#"  |u.u|  "#],
            },
            PetKind::Star => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"    ^    "#, r#" -(-.-)- "#, r#"   / \   "#]
                    } else {
                        [r#"    ^    "#, r#" -(o.o)- "#, r#"   / \   "#]
                    }
                }
                CatMood::WatchingLeft => [r#"    ^    "#, r#" -(<.<)- "#, r#"   / \   "#],
                CatMood::WatchingCenter => [r#"    ^    "#, r#" -(•.•)- "#, r#"   / \   "#],
                CatMood::WatchingRight => [r#"    ^    "#, r#" -(>.>)- "#, r#"   / \   "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"    ^   ?"#, r#" -(o.O)- "#, r#"  ~/ \~  "#],
                    _ => [r#"    ^   ✧"#, r#" -(O.o)- "#, r#"   / \   "#],
                },
                CatMood::Happy => [r#"    ✧    "#, r#" -(^w^)- "#, r#"   ♥ ♥   "#],
                CatMood::Sleepy => [r#"    ^   z"#, r#" -(u.u)- "#, r#"   / \   "#],
            },
            PetKind::Moth => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  \/ \/  "#, r#" ((-.-)) "#, r#"   ^ ^   "#]
                    } else {
                        [r#"  \/ \/  "#, r#" ((o.o)) "#, r#"   ^ ^   "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  \/ \/  "#, r#" ((<.<)) "#, r#"   ^ ^   "#],
                CatMood::WatchingCenter => [r#"  \/ \/  "#, r#" ((•.•)) "#, r#"   ^ ^   "#],
                CatMood::WatchingRight => [r#"  \/ \/  "#, r#" ((>.>)) "#, r#"   ^ ^   "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  \/ \/ ?"#, r#" ((o.O)) "#, r#"   ~ ~   "#],
                    _ => [r#"  \/ \/ ."#, r#" ((O.o)) "#, r#"   ^ ^   "#],
                },
                CatMood::Happy => [r#"  \/ \/  "#, r#" ((^w^)) "#, r#"   ♥ ♥   "#],
                CatMood::Sleepy => [r#"  \/ \/ z"#, r#" ((u.u)) "#, r#"   _ _   "#],
            },
            PetKind::Dino => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"   ___   "#, r#"  (-.-)> "#, r#"  /|__|  "#]
                    } else {
                        [r#"   ___   "#, r#"  (o.o)> "#, r#"  /|__|  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"   ___   "#, r#"  (<.<)> "#, r#"  /|__|  "#],
                CatMood::WatchingCenter => [r#"   ___   "#, r#"  (•.•)> "#, r#"  /|__|  "#],
                CatMood::WatchingRight => [r#"   ___   "#, r#"  (>.>)> "#, r#"  /|__|  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"   ___  ?"#, r#"  (o.O)> "#, r#"  /|~~|  "#],
                    _ => [r#"   ___  ."#, r#"  (O.o)> "#, r#"  /|__|  "#],
                },
                CatMood::Happy => [r#"   ___   "#, r#"  (^w^)> "#, r#"  /|♥_|  "#],
                CatMood::Sleepy => [r#"   ___  z"#, r#"  (u.u)> "#, r#"  /|__|  "#],
            },
            PetKind::Crab => match self {
                CatMood::Idle => {
                    if blink {
                        [r#" (\-.-/) "#, r#"  (===)  "#, r#"  "" ""  "#]
                    } else {
                        [r#" (\o.o/) "#, r#"  (===)  "#, r#"  "" ""  "#]
                    }
                }
                CatMood::WatchingLeft => [r#" (\<.</) "#, r#"  (===)  "#, r#"  "" ""  "#],
                CatMood::WatchingCenter => [r#" (\•.•/) "#, r#"  (===)  "#, r#"  "" ""  "#],
                CatMood::WatchingRight => [r#" (\>.>/) "#, r#"  (===)  "#, r#"  "" ""  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" (\o.O/)?"#, r#"  (~=~)  "#, r#"  "" ""  "#],
                    _ => [r#" (\O.o/)."#, r#"  (===)  "#, r#"  "" ""  "#],
                },
                CatMood::Happy => [r#" (\^w^/) "#, r#"  (♥=♥)  "#, r#"  "" ""  "#],
                CatMood::Sleepy => [r#" (\u.u/)z"#, r#"  (___)  "#, r#"  "" ""  "#],
            },
            PetKind::Raccoon => match self {
                CatMood::Idle => {
                    if blink {
                        [r#" /\___/\ "#, r#" [-===-] "#, r#"  > ω <  "#]
                    } else {
                        [r#" /\___/\ "#, r#" [o===o] "#, r#"  > ω <  "#]
                    }
                }
                CatMood::WatchingLeft => [r#" /\___/\ "#, r#" [<===<] "#, r#"  > ω <  "#],
                CatMood::WatchingCenter => [r#" /\___/\ "#, r#" [•===•] "#, r#"  > ω <  "#],
                CatMood::WatchingRight => [r#" /\___/\ "#, r#" [>===>] "#, r#"  > ω <  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" /\___/\?"#, r#" [o===O] "#, r#"  > ~ <  "#],
                    _ => [r#" /\___/\."#, r#" [O===o] "#, r#"  > ω <  "#],
                },
                CatMood::Happy => [r#" /\___/\ "#, r#" [^===^] "#, r#"  > ♥ <  "#],
                CatMood::Sleepy => [r#" /\___/\z"#, r#" [u===u] "#, r#"  > _ <  "#],
            },
            PetKind::Snail => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"    - -  "#, r#"  @(___) "#, r#"   ~~~~  "#]
                    } else {
                        [r#"    o o  "#, r#"  @(___) "#, r#"   ~~~~  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"    < <  "#, r#"  @(___) "#, r#"   ~~~~  "#],
                CatMood::WatchingCenter => [r#"    • •  "#, r#"  @(___) "#, r#"   ~~~~  "#],
                CatMood::WatchingRight => [r#"    > >  "#, r#"  @(___) "#, r#"   ~~~~  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"    o O ?"#, r#"  @(___) "#, r#"   ≈≈≈≈  "#],
                    _ => [r#"    O o ."#, r#"  @(___) "#, r#"   ~~~~  "#],
                },
                CatMood::Happy => [r#"    ^ ^  "#, r#"  @(_♥_) "#, r#"   ~~~~  "#],
                CatMood::Sleepy => [r#"    u u z"#, r#"  @(___) "#, r#"   ____  "#],
            },
            PetKind::Bee => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  _) (_  "#, r#" (-=-= ) "#, r#"   " "   "#]
                    } else {
                        [r#"  _) (_  "#, r#" (o=o=o) "#, r#"   " "   "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  _) (_  "#, r#" (<===<) "#, r#"   " "   "#],
                CatMood::WatchingCenter => [r#"  _) (_  "#, r#" (•===•) "#, r#"   " "   "#],
                CatMood::WatchingRight => [r#"  _) (_  "#, r#" (>===>) "#, r#"   " "   "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  _) (_ ?"#, r#" (o===O) "#, r#"   ~ ~   "#],
                    _ => [r#"  _) (_ ."#, r#" (O===o) "#, r#"   " "   "#],
                },
                CatMood::Happy => [r#"  _) (_ ♪"#, r#" (^♥=♥^) "#, r#"   " "   "#],
                CatMood::Sleepy => [r#"  _) (_ z"#, r#" (u===u) "#, r#"   _ _   "#],
            },
            PetKind::Vampire => match self {
                CatMood::Idle => {
                    if blink {
                        [r#" /\___/\ "#, r#" ( -,- ) "#, r#"  \^w^/  "#]
                    } else {
                        [r#" /\___/\ "#, r#" ( o,o ) "#, r#"  \^w^/  "#]
                    }
                }
                CatMood::WatchingLeft => [r#" /\___/\ "#, r#" ( <,< ) "#, r#"  \^w^/  "#],
                CatMood::WatchingCenter => [r#" /\___/\ "#, r#" ( •,• ) "#, r#"  \^w^/  "#],
                CatMood::WatchingRight => [r#" /\___/\ "#, r#" ( >,> ) "#, r#"  \^w^/  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" /\___/\?"#, r#" ( o,O ) "#, r#"  \~~~   "#],
                    _ => [r#" /\___/\."#, r#" ( O,o ) "#, r#"  \^w^/  "#],
                },
                CatMood::Happy => [r#" /\___/\ "#, r#" ( ^,^ ) "#, r#"  \♥w♥/  "#],
                CatMood::Sleepy => [r#" /\___/\z"#, r#" ( u,u ) "#, r#"  \___/  "#],
            },
            PetKind::Pufferfish => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  _\|/_  "#, r#" <(-.-)> "#, r#"  `/|\'  "#]
                    } else {
                        [r#"  _\|/_  "#, r#" <(o.o)> "#, r#"  `/|\'  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  _\|/_  "#, r#" <(<.<)> "#, r#"  `/|\'  "#],
                CatMood::WatchingCenter => [r#"  _\|/_  "#, r#" <(•.•)> "#, r#"  `/|\'  "#],
                CatMood::WatchingRight => [r#"  _\|/_  "#, r#" <(>.>)> "#, r#"  `/|\'  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" *\|/* ?"#, r#" <(O.O)> "#, r#"  `/|\'  "#],
                    _ => [r#"  _\|/_ ."#, r#" <(o.O)> "#, r#"  `/|\'  "#],
                },
                CatMood::Happy => [r#"  _\|/_  "#, r#" <(^w^)> "#, r#"  `♥|♥'  "#],
                CatMood::Sleepy => [r#"  _\|/_ z"#, r#" <(u.u)> "#, r#"  `/|\'  "#],
            },
            PetKind::Chameleon => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"   ,__,  "#, r#"  (-.-)@ "#, r#"  `---'  "#]
                    } else {
                        [r#"   ,__,  "#, r#"  (o.o)@ "#, r#"  `---'  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"   ,__,  "#, r#"  (<.<)@ "#, r#"  `---'  "#],
                CatMood::WatchingCenter => [r#"   ,__,  "#, r#"  (•.•)@ "#, r#"  `---'  "#],
                CatMood::WatchingRight => [r#"   ,__,  "#, r#"  (>.>)@ "#, r#"  `---'  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"   ,__, ?"#, r#"  (o.O)@ "#, r#"  `~~~'  "#],
                    _ => [r#"   ,__, ."#, r#"  (O.o)@ "#, r#"  `---'  "#],
                },
                CatMood::Happy => [r#"   ,__,  "#, r#"  (^w^)@ "#, r#"  `♥-♥'  "#],
                CatMood::Sleepy => [r#"   ,__, z"#, r#"  (u.u)@ "#, r#"  `___'  "#],
            },
            PetKind::Turtle => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  _____  "#, r#" /#####\ "#, r#" o(-.-)o "#]
                    } else {
                        [r#"  _____  "#, r#" /#####\ "#, r#" o(o.o)o "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  _____  "#, r#" /#####\ "#, r#" o(<.<)o "#],
                CatMood::WatchingCenter => [r#"  _____  "#, r#" /#####\ "#, r#" o(•.•)o "#],
                CatMood::WatchingRight => [r#"  _____  "#, r#" /#####\ "#, r#" o(>.>)o "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  _____ ?"#, r#" /#####\ "#, r#" o(o.O)o "#],
                    _ => [r#"  _____ ."#, r#" /#####\ "#, r#" o(O.o)o "#],
                },
                CatMood::Happy => [r#"  _____  "#, r#" /#####\ "#, r#" o(^♥^)o "#],
                CatMood::Sleepy => [r#"  _____ z"#, r#" /#####\ "#, r#" o(u.u)o "#],
            },
            PetKind::Cloud => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  .--.   "#, r#" (-.- ). "#, r#"  ' ' '  "#]
                    } else {
                        [r#"  .--.   "#, r#" (o.o ). "#, r#"  ' ' '  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  .--.   "#, r#" (<.< ). "#, r#"  ' ' '  "#],
                CatMood::WatchingCenter => [r#"  .--.   "#, r#" (•.• ). "#, r#"  ' ' '  "#],
                CatMood::WatchingRight => [r#"  .--.   "#, r#" (>.> ). "#, r#"  ' ' '  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  .--.  ?"#, r#" (o.O ). "#, r#"  ~ ~ ~  "#],
                    _ => [r#"  .--.  ."#, r#" (O.o ). "#, r#"  ' ' '  "#],
                },
                CatMood::Happy => [r#"  .--.   "#, r#" (^w^ ). "#, r#"  ♥ · ♥  "#],
                CatMood::Sleepy => [r#"  .--.  z"#, r#" (u.u ). "#, r#"  _ _ _  "#],
            },
            PetKind::Robot => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  .[|].  "#, r#" [ -_- ] "#, r#"  |___|  "#]
                    } else {
                        [r#"  .[|].  "#, r#" [ o_o ] "#, r#"  |___|  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  .[|].  "#, r#" [ <_< ] "#, r#"  |___|  "#],
                CatMood::WatchingCenter => [r#"  .[|].  "#, r#" [ •_• ] "#, r#"  |___|  "#],
                CatMood::WatchingRight => [r#"  .[|].  "#, r#" [ >_> ] "#, r#"  |___|  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  .[?].  "#, r#" [ o_O ] "#, r#"  |~_~|  "#],
                    _ => [r#"  .[.].  "#, r#" [ O_o ] "#, r#"  |___|  "#],
                },
                CatMood::Happy => [r#"  .[♥].  "#, r#" [ ^_^ ] "#, r#"  |___|  "#],
                CatMood::Sleepy => [r#"  .[z].  "#, r#" [ u_u ] "#, r#"  |___|  "#],
            },
            PetKind::Dumpling => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  _~~~_  "#, r#" ( -.- ) "#, r#"  `---'  "#]
                    } else {
                        [r#"  _~~~_  "#, r#" ( o.o ) "#, r#"  `---'  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  _~~~_  "#, r#" ( <.< ) "#, r#"  `---'  "#],
                CatMood::WatchingCenter => [r#"  _~~~_  "#, r#" ( •.• ) "#, r#"  `---'  "#],
                CatMood::WatchingRight => [r#"  _~~~_  "#, r#" ( >.> ) "#, r#"  `---'  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  _~~~_ ?"#, r#" ( o.O ) "#, r#"  `~~~'  "#],
                    _ => [r#"  _~~~_ ."#, r#" ( O.o ) "#, r#"  `---'  "#],
                },
                CatMood::Happy => [r#"  _~~~_  "#, r#" ( ^w^ ) "#, r#"  `♥_♥'  "#],
                CatMood::Sleepy => [r#"  _~~~_ z"#, r#" ( u.u ) "#, r#"  `---'  "#],
            },
            PetKind::Ferret => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  o__o   "#, r#" (-ᴥ- )~ "#, r#"  \___\  "#]
                    } else {
                        [r#"  o__o   "#, r#" (oᴥo )~ "#, r#"  \___\  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  o__o   "#, r#" (<ᴥ< )~ "#, r#"  \___\  "#],
                CatMood::WatchingCenter => [r#"  o__o   "#, r#" (•ᴥ• )~ "#, r#"  \___\  "#],
                CatMood::WatchingRight => [r#"  o__o   "#, r#" (>ᴥ> )~ "#, r#"  \___\  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  o__o  ?"#, r#" (oᴥO )≈ "#, r#"  \~~~\  "#],
                    _ => [r#"  o__o  ."#, r#" (Oᴥo )~ "#, r#"  \___\  "#],
                },
                CatMood::Happy => [r#"  o__o   "#, r#" (^ᴥ^ )♥ "#, r#"  \___\  "#],
                CatMood::Sleepy => [r#"  o__o  z"#, r#" (uᴥu )_ "#, r#"  \___\  "#],
            },
            PetKind::Deer => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  \|/\|/ "#, r#"  (-.-)  "#, r#"  /   \  "#]
                    } else {
                        [r#"  \|/\|/ "#, r#"  (o.o)  "#, r#"  /   \  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  \|/\|/ "#, r#"  (<.<)  "#, r#"  /   \  "#],
                CatMood::WatchingCenter => [r#"  \|/\|/ "#, r#"  (•.•)  "#, r#"  /   \  "#],
                CatMood::WatchingRight => [r#"  \|/\|/ "#, r#"  (>.>)  "#, r#"  /   \  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  \|/\|/?"#, r#"  (o.O)  "#, r#"  / ~ \  "#],
                    _ => [r#"  \|/\|/."#, r#"  (O.o)  "#, r#"  /   \  "#],
                },
                CatMood::Happy => [r#"  \|/\|/ "#, r#"  (^w^)  "#, r#"  / ♥ \  "#],
                CatMood::Sleepy => [r#"  \|/\|/z"#, r#"  (u.u)  "#, r#"  / _ \  "#],
            },
            PetKind::Butterfly => match self {
                CatMood::Idle => {
                    if blink {
                        [r#" (\   /) "#, r#" ( -.- ) "#, r#"  (/ \)  "#]
                    } else {
                        [r#" (\   /) "#, r#" ( o.o ) "#, r#"  (/ \)  "#]
                    }
                }
                CatMood::WatchingLeft => [r#" (\   /) "#, r#" ( <.< ) "#, r#"  (/ \)  "#],
                CatMood::WatchingCenter => [r#" (\   /) "#, r#" ( •.• ) "#, r#"  (/ \)  "#],
                CatMood::WatchingRight => [r#" (\   /) "#, r#" ( >.> ) "#, r#"  (/ \)  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" (\   /)?"#, r#" ( o.O ) "#, r#"  (/~\)  "#],
                    _ => [r#" (\   /)."#, r#" ( O.o ) "#, r#"  (/ \)  "#],
                },
                CatMood::Happy => [r#" (\   /) "#, r#" ( ^w^ ) "#, r#"  (♥ ♥)  "#],
                CatMood::Sleepy => [r#" (\   /)z"#, r#" ( u.u ) "#, r#"  (/ \)  "#],
            },
            PetKind::PenguinEmperor => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  .^_^.  "#, r#"  (-v-)  "#, r#"  /###\  "#]
                    } else {
                        [r#"  .^_^.  "#, r#"  (ovo)  "#, r#"  /###\  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  .^_^.  "#, r#"  (<v<)  "#, r#"  /###\  "#],
                CatMood::WatchingCenter => [r#"  .^_^.  "#, r#"  (•v•)  "#, r#"  /###\  "#],
                CatMood::WatchingRight => [r#"  .^_^.  "#, r#"  (>v>)  "#, r#"  /###\  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  .^_^. ?"#, r#"  (ovO)  "#, r#"  /###\  "#],
                    _ => [r#"  .^_^. ."#, r#"  (Ovo)  "#, r#"  /###\  "#],
                },
                CatMood::Happy => [r#"  .^_^.  "#, r#"  (^v^)  "#, r#"  /♥#♥\  "#],
                CatMood::Sleepy => [r#"  .^_^. z"#, r#"  (uvu)  "#, r#"  /###\  "#],
            },
            PetKind::Koi => match self {
                CatMood::Idle => {
                    if blink {
                        [r#"  <*)))  "#, r#"  (-.-)≈ "#, r#"   )))>  "#]
                    } else {
                        [r#"  <*)))  "#, r#"  (o.o)≈ "#, r#"   )))>  "#]
                    }
                }
                CatMood::WatchingLeft => [r#"  <*)))  "#, r#"  (<.<)≈ "#, r#"   )))>  "#],
                CatMood::WatchingCenter => [r#"  <*)))  "#, r#"  (•.•)≈ "#, r#"   )))>  "#],
                CatMood::WatchingRight => [r#"  <*)))  "#, r#"  (>.>)≈ "#, r#"   )))>  "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#"  <*))) ?"#, r#"  (o.O)≈ "#, r#"   )))~  "#],
                    _ => [r#"  <*))) ."#, r#"  (O.o)≈ "#, r#"   )))>  "#],
                },
                CatMood::Happy => [r#"  <*)))  "#, r#"  (^w^)♥ "#, r#"   )))>  "#],
                CatMood::Sleepy => [r#"  <*))) z"#, r#"  (u.u)_ "#, r#"   )))>  "#],
            },
            PetKind::Yeti => match self {
                CatMood::Idle => {
                    if blink {
                        [r#" (\___/) "#, r#" ( -ᴥ- ) "#, r#" /UUUUU\ "#]
                    } else {
                        [r#" (\___/) "#, r#" ( oᴥo ) "#, r#" /UUUUU\ "#]
                    }
                }
                CatMood::WatchingLeft => [r#" (\___/) "#, r#" ( <ᴥ< ) "#, r#" /UUUUU\ "#],
                CatMood::WatchingCenter => [r#" (\___/) "#, r#" ( •ᴥ• ) "#, r#" /UUUUU\ "#],
                CatMood::WatchingRight => [r#" (\___/) "#, r#" ( >ᴥ> ) "#, r#" /UUUUU\ "#],
                CatMood::Thinking => match (tick / 4) % 2 {
                    0 => [r#" (\___/)?"#, r#" ( oᴥO ) "#, r#" /~~~~~/ "#],
                    _ => [r#" (\___/)."#, r#" ( Oᴥo ) "#, r#" /UUUUU\ "#],
                },
                CatMood::Happy => [r#" (\___/) "#, r#" ( ^ᴥ^ ) "#, r#" /♥UUU♥\ "#],
                CatMood::Sleepy => [r#" (\___/)z"#, r#" ( uᴥu ) "#, r#" /UUUUU\ "#],
            },
        }
    }

    pub fn caption(self) -> &'static str {
        match self {
            CatMood::Idle => "watching",
            CatMood::WatchingLeft => "reading ←",
            CatMood::WatchingCenter => "reading ·",
            CatMood::WatchingRight => "reading →",
            CatMood::Thinking => "thinking..",
            CatMood::Happy => "happy!",
            CatMood::Sleepy => "dozing...",
        }
    }
}

/// Generates a randomized cat logo built on the exact same 5-line ASCII skeleton,
/// varying only ears/hat, eyes, whiskers/nose, collar/accessory, and tail/sparkle.
#[derive(Debug, Clone)]
pub struct CatLogo {
    pub lines: [String; 5],
    pub trait_label: String,
}

pub fn generate_random_cat_logo(seed: u64) -> CatLogo {
    let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut next = |len: usize| -> usize {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((s >> 33) as usize) % len
    };

    const TOP_DECOR: &[(&str, &str)] = &[
        ("   /\\_____/\\    ", "classic ears"),
        ("  _/\\_____/\\_   ", "fluffy ears"),
        ("   /\\__^__/\\    ", "little bow"),
        ("   /\\_[*]_/\\    ", "tiny star"),
        ("   /\\ [≡] /\\    ", "top hat"),
        ("   /\\_~o~_/\\    ", "crown"),
        ("  ✧/\\_____/\\✧   ", "sparkly"),
        ("   /\\_____/\\ ♪  ", "humming"),
    ];
    const EYES: &[(&str, &str)] = &[
        ("  /  o   o  \\   ", "curious"),
        ("  /  •   •  \\   ", "bright-eyed"),
        ("  /  ^   ^  \\   ", "smiling"),
        ("  /  -   -  \\   ", "sleepy"),
        ("  /  ò   ó  \\   ", "fierce"),
        ("  /  ✧   ✧  \\   ", "starry"),
        ("  / [o]-[o] \\   ", "glasses"),
        ("  /  =   =  \\   ", "chill"),
    ];
    const SNOUTS: &[(&str, &str)] = &[
        (" ( ==  ω  == )  ", "sweet"),
        (" ( ==  ^  == )  ", "smug"),
        (" ( ==  w  == )  ", "playful"),
        (" ( ==  .  == )  ", "tiny"),
        (" ( ==  v  == )  ", "polite"),
        (" ( --  ω  -- )  ", "long whiskers"),
        (" ( ~~  o  ~~ )  ", "surprised"),
    ];
    const COLLARS: &[&str] = &[
        "  \\  (♡)    /   ",
        "  \\  (•)    /   ",
        "  \\  (=)    /   ",
        "  \\  [x]    /   ",
        "  \\  ~~~    /   ",
        "  \\  ✦✦     /   ",
    ];
    const PAWS: &[&str] = &[
        "   (\")___(\") ~  ",
        "   (\")___(\") ∫  ",
        "   /U\\___/U\\ ~  ",
        "   (w)___(w) s  ",
        "   (\")_._(\") ?  ",
        "   (\")___(\") ♥  ",
    ];

    let (top, top_name) = TOP_DECOR[next(TOP_DECOR.len())];
    let (eyes, eye_name) = EYES[next(EYES.len())];
    let (snout, snout_name) = SNOUTS[next(SNOUTS.len())];
    let collar = COLLARS[next(COLLARS.len())];
    let paws = PAWS[next(PAWS.len())];

    CatLogo {
        lines: [
            top.to_string(),
            eyes.to_string(),
            snout.to_string(),
            collar.to_string(),
            paws.to_string(),
        ],
        trait_label: format!("{} · {} · {}", top_name, eye_name, snout_name),
    }
}

pub fn time_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(42)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cat_tracks_cursor_position() {
        assert_eq!(CatMood::from_input(30, 2, false, 10, 10, 0), CatMood::WatchingLeft);
        assert_eq!(CatMood::from_input(30, 15, false, 10, 10, 0), CatMood::WatchingCenter);
        assert_eq!(CatMood::from_input(30, 28, false, 10, 10, 0), CatMood::WatchingRight);
    }

    #[test]
    fn cat_thinks_when_generating() {
        assert_eq!(CatMood::from_input(10, 5, true, 50, 50, 0), CatMood::Thinking);
    }

    #[test]
    fn all_pets_return_three_lines_for_every_mood() {
        for pet in PetKind::ALL {
            for mood in CatMood::ALL {
                let lines = mood.lines_for(*pet, 10);
                assert_eq!(lines.len(), 3);
            }
        }
    }

    #[test]
    fn random_cat_logos_vary_attributes_on_same_skeleton() {
        let a = generate_random_cat_logo(1);
        let b = generate_random_cat_logo(99999);
        assert_eq!(a.lines.len(), 5);
        assert_eq!(b.lines.len(), 5);
        assert!(a.lines != b.lines || a.trait_label != b.trait_label);
    }
}
