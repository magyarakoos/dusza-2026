#[derive(Debug, PartialEq)]
pub enum Token {
    // Commands
    Set,
    If,
    Else,
    While,
    Step,
    Turn,
    Mine,
    Print,
    // keywords used by commands
    Forward,
    By,
    Here,
    To,
    // functions
    IsThere,
    // binary operators
    Plus,
    Minus,
    Multiply,
    Equal,
    NotEqual,
    LessThan,
    LessEqual,
    GreaterThan,
    GreaterEqual,
    And,
    Or,
    // unary operators
    Not,
    // value types
    BooleanLit { value: bool },
    Ident { name: String },
    Number { value: i64 },
    // code structure
    Indent,
    Dedent,
    Newline,
}
