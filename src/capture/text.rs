/// Names a Windows notification id as a card id.
pub fn toast_id(windows_id: u32) -> String {
    format!("windows-{windows_id}")
}

/// Turns the text lines of a toast into a card title and body.
pub fn title_and_body(texts: &[String], app_name: Option<&str>, id: u32) -> (String, String) {
    let id_line = format!("Notification ID {id}");
    match texts {
        [] => match app_name {
            Some(app) => (app.to_string(), id_line),
            None => ("Windows notification".to_string(), id_line),
        },
        [only] => match app_name {
            Some(app) => (only.clone(), format!("{app}\n{id_line}")),
            None => (only.clone(), id_line),
        },
        [first, rest @ ..] => (first.clone(), rest.join("\n")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn toast_id_has_windows_prefix() {
        assert_eq!(toast_id(42), "windows-42");
    }

    #[test]
    fn rest_of_the_lines_form_the_body() {
        let (title, body) = title_and_body(&lines(&["first", "second", "third"]), Some("Mail"), 9);
        assert_eq!(title, "first");
        assert_eq!(body, "second\nthird");
    }

    #[test]
    fn no_text_uses_app_name_and_id() {
        let (title, body) = title_and_body(&[], Some("Mail"), 7);
        assert_eq!(title, "Mail");
        assert_eq!(body, "Notification ID 7");
    }

    #[test]
    fn no_text_and_no_app_uses_fallback_title() {
        let (title, body) = title_and_body(&[], None, 7);
        assert_eq!(title, "Windows notification");
        assert_eq!(body, "Notification ID 7");
    }

    #[test]
    fn single_line_with_app_name() {
        let (title, body) = title_and_body(&lines(&["Hello"]), Some("Mail"), 7);
        assert_eq!(title, "Hello");
        assert_eq!(body, "Mail\nNotification ID 7");
    }

    #[test]
    fn single_line_without_app_name() {
        let (title, body) = title_and_body(&lines(&["Hello"]), None, 7);
        assert_eq!(title, "Hello");
        assert_eq!(body, "Notification ID 7");
    }
}
