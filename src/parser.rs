#[derive(Debug, PartialEq)]
enum State {
    Initial, // Starting state
    Unquoted, // Parsing unquoted text
    DoubleQuoted, // Parsing text within double quotes
    SingleQuoted, // Parsing text within single quotes
    Escaping, // Handling escape sequences
}

pub fn parse(input: &str) -> Result<Vec<String>, String> {
    // ... (Your parser implementation goes here) ...
    let mut tokens: Vec<String> = Vec::new();
    let mut current_token = String::new();
    let mut state = State::Initial;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match state {
            // ... (Your full state machine logic from before) ...
            State::Initial => match c {
                ' ' | '\t' => {}
                '\"' => state = State::DoubleQuoted,
                '\'' => state = State::SingleQuoted,
                '\\' => state = State::Escaping,
                _ => {
                    current_token.push(c);
                    state = State::Unquoted;
                }
            },
            State::Unquoted => match c {
                ' ' | '\t' => {
                    tokens.push(std::mem::take(&mut current_token));
                    state = State::Initial;
                }
                '\"' => state = State::DoubleQuoted,
                '\'' => state = State::SingleQuoted,
                '\\' => state = State::Escaping,
                _ => current_token.push(c),
            },
            State::DoubleQuoted => match c {
                '\"' => state = State::Unquoted,
                '\\' => state = State::Escaping,
                _ => current_token.push(c),
            },
            State::SingleQuoted => match c {
                '\'' => state = State::Unquoted,
                _ => current_token.push(c),
            },
            State::Escaping => {
                current_token.push(c);
                state = State::Unquoted;
            }
        }
    }

    if state == State::DoubleQuoted || state == State::SingleQuoted {
        return Err(String::from("Unmatched quote in command line"));
    }

    if !current_token.is_empty() {
        tokens.push(current_token);
    }

    Ok(tokens)
}