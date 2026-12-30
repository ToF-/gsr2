use crate::env::default_values::SPACE_REPLACEMENT_CHAR_FOR_TAGS;
use crate::gui::key_input::Action;
use crate::gui::key_input::KeyInput;
use crate::gui::key_input::KeyInputMode;
use crate::gui::key_input::KeyInputRules;
use crate::model::find::Find;
use crate::model::tags::Tags;

pub fn label_change_entry(completion_tags: Tags) -> KeyInput {
    KeyInput::new(
        "Enter a label",
        Some(completion_tags),
        KeyInputMode::Entry,
        |_, ch| matches!(ch, 'a'..='z' |'A'..='Z' | '0'..='9' | '-' | '_' | ' '),
        |s, ch| {
            let mut input = s;
            if ch.is_ascii_uppercase() {
                input.push(ch.to_lowercase().next().unwrap())
            } else if ch.is_ascii_whitespace() {
                input.push(SPACE_REPLACEMENT_CHAR_FOR_TAGS)
            } else {
                input.push(ch)
            }
            input
        },
        Action::Label,
    )
}

pub fn add_tags_entry(completion_tags: Tags) -> KeyInput {
    KeyInput::new(
        "Enter new tags to add",
        Some(completion_tags),
        KeyInputMode::Entry,
        |_, ch| matches!(ch, 'a'..='z' |'A'..='Z' | '0'..='9' | '-' | '_' | ' ' | ','),
        |s, ch| {
            let mut input = s;
            if ch.is_ascii_uppercase() {
                input.push(ch.to_lowercase().next().unwrap())
            } else if ch.is_ascii_whitespace() {
                input.push(SPACE_REPLACEMENT_CHAR_FOR_TAGS)
            } else {
                input.push(ch)
            }
            input
        },
        Action::AddTag,
    )
}

pub fn add_new_category() -> KeyInput {
    KeyInput::new(
        "Enter a new category",
        None,
        KeyInputMode::Entry,
        |_, ch| matches!(ch, 'a'..='z' |'A'..='Z' | '0'..='9' | '-' | '_' ),
        |s, ch| {
            let mut input = s;
            if ch.is_ascii_uppercase() {
                input.push(ch.to_lowercase().next().unwrap())
            } else if ch.is_ascii_whitespace() {
                input.push(SPACE_REPLACEMENT_CHAR_FOR_TAGS)
            } else {
                input.push(ch)
            }
            input
        },
        Action::SelectCategoryAddTarget,
    )
}

pub fn number_entry() -> KeyInput {
    KeyInput::new(
        "Enter an initial number and increment for the selected picture(s)",
        None,
        KeyInputMode::Entry,
        |_, ch| matches!(ch, '0'..='9' | ' '),
        |s, ch| {
            let mut input = s;
            input.push(ch);
            input
        },
        move |s: String| {
            let mut initial: u32 = 0;
            let mut increment: u32 = 1;
            let mut parts = s.split_whitespace();
            if let Some(part) = parts.next()
                && let Ok(n) = part.parse()
            {
                initial = n
            };
            if let Some(part) = parts.next()
                && let Ok(n) = part.parse()
            {
                increment = n
            };
            Action::Number(initial, increment)
        },
    )
}

pub fn remove_tags_entry(completion_tags: Tags) -> KeyInput {
    KeyInput::new(
        "Enter new tags to remove",
        Some(completion_tags),
        KeyInputMode::Entry,
        |_, ch| matches!(ch, 'a'..='z' |'A'..='Z' | '0'..='9' | '-' | '_' | ' ' | ','),
        |s, ch| {
            let mut input = s;
            if ch.is_ascii_uppercase() {
                input.push(ch.to_lowercase().next().unwrap())
            } else if ch.is_ascii_whitespace() {
                input.push(SPACE_REPLACEMENT_CHAR_FOR_TAGS)
            } else {
                input.push(ch)
            }
            input
        },
        Action::RemoveTag,
    )
}

pub fn jump_entry() -> KeyInput {
    KeyInput::new(
        "Enter a picture number",
        None,
        KeyInputMode::Entry,
        |_, ch| ch.is_ascii_digit(),
        |s, ch| {
            let mut input = s;
            input.push(ch);
            input
        },
        move |s: String| Action::JumpToIndex(s.parse().unwrap_or(0)),
    )
}
pub fn rename_entry() -> KeyInput {
    KeyInput::new(
        "Enter a name",
        None,
        KeyInputMode::Entry,
        |_, ch| matches!(ch, 'a'..='z' |'A'..='Z' | '0'..='9' | '-' | '_' ),
        |s, ch| {
            let mut input = s;
            if ch.is_ascii_uppercase() {
                input.push(ch.to_lowercase().next().unwrap())
            } else if ch.is_ascii_whitespace() {
                input.push(SPACE_REPLACEMENT_CHAR_FOR_TAGS)
            } else {
                input.push(ch)
            }
            input
        },
        Action::Rename,
    )
}

pub fn extraction_file_name_entry() -> KeyInput {
    KeyInput::new(
        "Enter a file name for extraction",
        None,
        KeyInputMode::Entry,
        |_, ch| matches!(ch, 'a'..='z' |'A'..='Z' | '0'..='9' | '-' | '_' | '.' ),
        |s, ch| {
            let mut input = s;
            if ch.is_ascii_uppercase() {
                input.push(ch.to_lowercase().next().unwrap())
            } else if ch.is_ascii_whitespace() {
                input.push(SPACE_REPLACEMENT_CHAR_FOR_TAGS)
            } else {
                input.push(ch)
            }
            input
        },
        move |s: String| Action::ExtractFileNames(s),
    )
}

pub fn target_directory_entry() -> KeyInput {
    KeyInput::new(
        "Enter a target directory for selected pictures",
        None,
        KeyInputMode::Entry,
        |_, _| true,
        |s, ch| {
            let mut input = s;
            input.push(ch);
            input
        },
        Action::MoveSelectedPicture,
    )
}

pub fn confirm_delete_entry() -> KeyInput {
    KeyInput::new(
        "Delete the selected pictures ?",
        None,
        KeyInputMode::Entry,
        |_, ch| matches!(ch, 'y' | 'e' | 's' | 'n' | 'o'),
        |s, ch| {
            let mut input = s;
            input.push(ch);
            input
        },
        Action::DeleteSelectedPicture,
    )
}

pub fn find_criteria_entry(find_criteria: Find, completion_tags: Tags) -> KeyInput {
    let find = find_criteria;
    KeyInput::new(
        &format!("Enter criteria for finding on {}", find.clone()),
        match find {
            Find::AllTags | Find::SomeTags => Some(completion_tags),
            _ => None,
        },
        KeyInputMode::Entry,
        match find {
            Find::AllTags | Find::SomeTags => {
                |_, ch| matches!(ch, 'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | ' ' | ',')
            }
            _ => |_, _| true,
        },
        match find {
            Find::AllTags | Find::SomeTags => |s: String, ch: char| {
                let mut input = s;
                if ch.is_ascii_uppercase() {
                    input.push(ch.to_lowercase().next().unwrap())
                } else if ch.is_ascii_whitespace() {
                    input.push(SPACE_REPLACEMENT_CHAR_FOR_TAGS)
                } else {
                    input.push(ch)
                }
                input
            },
            _ => |s: String, ch: char| {
                let mut input = s;
                input.push(ch);
                input
            },
        },
        move |s: String| Action::Find(find, s),
    )
}

pub fn select_criteria_entry(find_criteria: Find, completion_tags: Tags) -> KeyInput {
    let find = find_criteria;
    KeyInput::new(
        &format!("Enter criteria for selecting on {}", find.clone()),
        match find {
            Find::AllTags | Find::SomeTags => Some(completion_tags),
            _ => None,
        },
        KeyInputMode::Entry,
        match find {
            Find::AllTags | Find::SomeTags => {
                |_, ch| matches!(ch, 'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | ' ' | ',')
            }
            _ => |_, _| true,
        },
        match find {
            Find::AllTags | Find::SomeTags => |s: String, ch: char| {
                let mut input = s;
                if ch.is_ascii_uppercase() {
                    input.push(ch.to_lowercase().next().unwrap())
                } else if ch.is_ascii_whitespace() {
                    input.push(SPACE_REPLACEMENT_CHAR_FOR_TAGS)
                } else {
                    input.push(ch)
                }
                input
            },
            _ => |s: String, ch: char| {
                let mut input = s;
                input.push(ch);
                input
            },
        },
        move |s: String| Action::Select(find, s),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tags::tags_from_str;
    use gtk::gdk::Key;

    #[test]
    fn given_a_simple_key_append_that_to_the_input() {
        let key_input = label_change_entry(tags_from_str("foo,bar,bartleby,law"));
        let status = key_input.edit("fi", Key::from_name("b").unwrap());
        assert_eq!("fib", &status.input());
    }
    #[test]
    fn given_an_illegal_key_input_does_not_change() {
        let key_input = label_change_entry(tags_from_str("foo,bar,bartleby,law"));
        let status = key_input.edit("fi", Key::from_name("numbersign").unwrap());
        assert_eq!("fi", &status.input());
    }
    #[test]
    fn given_an_uppercase_key_input_is_converted_to_lowercase() {
        let key_input = label_change_entry(tags_from_str("foo,bar,bartleby,law"));
        let status = key_input.edit("fi", Key::from_name("B").unwrap());
        assert_eq!("fib", &status.input());
    }
    #[test]
    fn given_an_initial_input_that_is_too_short_complete_produce_no_candidates() {
        let key_input = label_change_entry(tags_from_str("foo,bar,bartleby,law"));
        let status = key_input.edit("f", Key::from_name("Tab").unwrap());
        assert_eq!(None, status.candidate_list_tip());
    }
    #[test]
    fn given_an_initial_input_that_completes_with_one_candidates_input_is_set_to_that() {
        let key_input = label_change_entry(tags_from_str("foo,bar,bartleby,law"));
        let status = key_input.edit("fo", Key::from_name("Tab").unwrap());
        assert_eq!(None, status.candidate_list_tip());
        assert_eq!("foo", &status.input());
    }
    #[test]
    fn given_an_initial_input_that_completes_with_two_candidates_these_candidates_are_tipped() {
        let key_input = label_change_entry(tags_from_str("foo,bar,bartleby,law"));
        let status = key_input.edit("ba", Key::from_name("Tab").unwrap());
        assert_eq!(
            Some("[ bar bartleby ]".to_string()),
            status.candidate_list_tip()
        );
        assert_eq!("ba", &status.input());
    }
    #[test]
    fn given_a_space_then_it_is_converted_to_dash() {
        let key_input = label_change_entry(tags_from_str("foo,bar,bartleby,law"));
        let status = key_input.edit("fib", Key::from_name("space").unwrap());
        assert_eq!("fib-", &status.input());
    }
    #[test]
    fn given_en_escape_then_it_returns_a_cancel_action() {
        let key_input = label_change_entry(tags_from_str("foo,bar,bartleby,law"));
        let status = key_input.edit("fib", Key::from_name("Escape").unwrap());
        assert_eq!(Some(Action::Cancel), status.result_action());
    }
    #[test]
    fn given_a_return_then_it_returns_the_input_and_its_specific_label_action() {
        let key_input = label_change_entry(tags_from_str("foo,bar,bartleby,law"));
        let status = key_input.edit("fib", Key::from_name("Return").unwrap());
        assert_eq!("fib", &status.input());
        assert_eq!(
            Some(Action::Label("fib".to_string())),
            status.result_action()
        );
    }
}
