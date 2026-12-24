//! Reading and writing amounts in Italian notation.
//!
//! # Grammar of an amount typed in the form (reference for the docs)
//!
//! ASCII whitespace around the text is ignored. An optional leading `-` is
//! the only sign. Then, in this order:
//!
//! 1. **Digits only** (`1234`, `000`) → whole number.
//! 2. **One comma followed by one or two digits**; the integer part is plain
//!    digits or a canonical dot grouping (`1234,56`, `1.234,56`, `0,5`) →
//!    Italian decimal.
//! 3. **No comma, two or more dots in canonical grouping** (`1.234.567`) →
//!    the dots are thousands separators.
//! 4. **No comma, one dot, canonical grouping** (`1.234`, `12.345`,
//!    `150.000`) → the dot is read as a thousands separator (1234; 12345;
//!    150000) and the reading is REPORTED (`read_dot_as_thousands`). This is
//!    the ambiguous form: the Italian reading wins because balance-sheet
//!    amounts are in euro and the interface is Italian.
//! 5. **No comma, one dot followed by one or two digits** (`1234.56`, `0.5`,
//!    `12.5`) → decimal point, as in earlier versions.
//! 6. **Everything else is an error** with a specific message
//!    ([`AmountError::message_it`]): three or more decimals (`1234.567`,
//!    `1234,567`, `1.234,567`, `0.500`, `01.234`, `1.2345`), because euro
//!    have two and a third one usually means a lost or misread separator;
//!    among these, the form of an English thousands grouping (`1,234`,
//!    `150,000`) has its own message; more than one comma; dots that are
//!    neither a canonical grouping nor a single decimal point (`1.2.3`,
//!    `1.23.456`); a comma before a dot (`1,234.56`, English notation);
//!    exponent notation, `inf`, `nan`, `+`, currency symbols, spaces or
//!    apostrophes inside the number, a lone `-`, `.5`, `5.`, `,5`, `5,`;
//!    a negative written as `(1.234)` or with a typographic dash (`−`, `–`),
//!    refused with the way to write it, because dropping the sign would turn
//!    a loss into a profit; a dash in place of the cents (`1.234,-`);
//!    letters (`1.234 euro`); invisible characters pasted from a PDF; any
//!    other character (non-ASCII digits included); and an absolute value
//!    of 1e15 or more ("importo fuori scala"), so that sums can never
//!    overflow or lose whole-euro precision.
//!
//! A *canonical grouping* is one to three digits, the first of which is not
//! `0`, followed by one or more groups of a dot and exactly three digits
//! (`\d{1,3}(\.\d{3})+` with a non-zero first digit). The non-zero rule
//! keeps `0.500` from being read as five hundred: it is refused (three
//! decimals).
//!
//! Nothing is guessed silently: every accepted text has exactly one reading,
//! and the one reading that differs from the pre-2026-12-24 behaviour (rule
//! 4) is reported to the user.
//!
//! The value is built by `str::parse::<f64>` on the cleaned `digits[.digits]`
//! string, so `1234,56` gives exactly the `f64` it always gave.

/// Largest accepted absolute value (exclusive): whole euro stay exact in `f64`.
pub const AMOUNT_CAP: f64 = 1e15;
/// Integer digits allowed by [`AMOUNT_CAP`].
const MAX_INTEGER_DIGITS: usize = 15;
/// Euro have two decimals, and the pages show two: nothing typed is hidden.
const MAX_DECIMALS: usize = 2;

/// An amount read from the form.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParsedAmount {
    pub value: f64,
    /// True only for rule 4: a single dot was read as a thousands separator
    /// (`1.234` → 1234). The caller must tell the user.
    pub read_dot_as_thousands: bool,
}

/// Why a text is not an amount. One variant per problem the user can fix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AmountError {
    Empty,
    MultipleCommas,
    BadGrouping,
    /// Three or more digits after the decimal comma or point.
    TooManyDecimals,
    /// `1,234`: a decimal to an Italian reader, a thousand to an English one.
    AmbiguousComma {
        negative: bool,
        thousands: u16,
        units: u16,
    },
    EnglishNotation,
    Exponent,
    NotANumber,
    PlusSign,
    CurrencySymbol,
    InnerSpace,
    Apostrophe,
    MisplacedMinus,
    LoneMinus,
    /// `(1.234)`, `−1.234`, `–1.234`: a negative as printed in accounts.
    NegativeNotation,
    /// `1.234,-`: a dash in place of the cents, not a minus sign.
    DashForCents,
    MissingDigits,
    Letters,
    InvisibleCharacter,
    InvalidCharacter(char),
    OutOfScale,
}

impl AmountError {
    /// Short Italian message: "Valore non valido", the reason, an example.
    pub fn message_it(&self) -> String {
        let reason = match self {
            AmountError::Empty => "campo vuoto. Scrivere un importo (es. 1234,56).".to_string(),
            AmountError::MultipleCommas => {
                "più di una virgola. La virgola separa solo i decimali (es. 1.234,56).".to_string()
            }
            AmountError::BadGrouping => {
                "punti in posizione non corretta. Usare il punto ogni tre cifre (es. 1.234.567) oppure nessun punto (es. 1234567).".to_string()
            }
            AmountError::TooManyDecimals => {
                "più di due decimali. Dopo la virgola vanno al massimo due cifre (es. 1234,56); il punto delle migliaia va ogni tre cifre (es. 1.234.567).".to_string()
            }
            AmountError::AmbiguousComma {
                negative,
                thousands,
                units,
            } => {
                // The sign is repeated, so that copying the example keeps it.
                let sign = if *negative { "-" } else { "" };
                let cents = units / 10;
                format!(
                    "«{sign}{thousands},{units:03}» è ambiguo. Per le migliaia scrivere {sign}{thousands}{units:03} oppure {sign}{thousands}.{units:03}; per un decimale usare al massimo due cifre (es. {sign}{thousands},{cents:02})."
                )
            }
            AmountError::EnglishNotation => {
                "notazione anglosassone (virgola per le migliaia, punto per i decimali): scrivere 1234,56 oppure 1.234,56.".to_string()
            }
            AmountError::Exponent => {
                "notazione esponenziale non ammessa. Scrivere l'importo per esteso (es. 100000).".to_string()
            }
            AmountError::NotANumber => "non è un numero. Scrivere un importo (es. 1234,56).".to_string(),
            AmountError::PlusSign => {
                "il segno + non è ammesso. Scrivere l'importo senza segno (es. 1234,56).".to_string()
            }
            AmountError::CurrencySymbol => {
                "togliere il simbolo di valuta. Scrivere solo l'importo (es. 1234,56).".to_string()
            }
            AmountError::InnerSpace => {
                "spazi all'interno del numero. Scrivere 1234 oppure 1.234,00.".to_string()
            }
            AmountError::Apostrophe => {
                "apostrofo come separatore. Scrivere 1234 oppure 1.234,00.".to_string()
            }
            AmountError::MisplacedMinus => {
                "il segno meno va una sola volta, davanti al numero (es. -1234,56).".to_string()
            }
            AmountError::LoneMinus => "manca il numero dopo il segno meno (es. -1234,56).".to_string(),
            AmountError::MissingDigits => {
                "mancano cifre prima o dopo il separatore decimale. Scrivere 0,5 oppure 5,0.".to_string()
            }
            AmountError::NegativeNotation => {
                "per un importo negativo usare il segno meno davanti al numero (es. -1234,56), non le parentesi o un altro trattino.".to_string()
            }
            AmountError::DashForCents => {
                "trattino al posto dei centesimi. Scrivere 1234 oppure 1.234,00.".to_string()
            }
            AmountError::Letters => {
                "contiene lettere. Scrivere solo l'importo, senza parole o sigle (es. 1234,56).".to_string()
            }
            AmountError::InvisibleCharacter => {
                "contiene un carattere invisibile, di solito copiato da un PDF. Svuotare il campo e riscrivere l'importo a mano (es. 1234,56).".to_string()
            }
            AmountError::InvalidCharacter(character) => format!(
                "carattere «{character}» non ammesso. Usare solo cifre, punto, virgola e segno meno davanti (es. 1234,56 oppure -1234,56)."
            ),
            AmountError::OutOfScale => {
                "importo fuori scala (massimo 999.999.999.999.999). Controllare le cifre.".to_string()
            }
        };
        format!("Valore non valido: {reason}")
    }
}

/// Parentheses and the dashes that look like a minus sign but are not `-`.
fn is_negative_notation(character: char) -> bool {
    matches!(
        character,
        '(' | ')' | '\u{2212}' | '\u{2010}'..='\u{2015}' | '\u{fe63}' | '\u{ff0d}'
    )
}

/// Characters that leave nothing to see on the page: zero-width characters,
/// text-direction marks, soft hyphen, byte-order mark, control characters.
fn is_invisible(character: char) -> bool {
    matches!(
        character,
        '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}'
    ) || (character.is_control() && !character.is_whitespace())
}

/// `1.234,-`, `1.234,--`, `1.234,–`, `1.234,=`: no cents, as on a cheque.
fn has_dash_for_cents(text: &str) -> bool {
    let without_dashes = text.trim_end_matches(|character: char| {
        matches!(character, '-' | '=') || is_negative_notation(character) && character != ')'
    });
    without_dashes.len() < text.len()
        && without_dashes
            .strip_suffix(',')
            .is_some_and(|amount| amount.ends_with(|c: char| c.is_ascii_digit()))
}

/// `1e5`, `1,5E-3`: an `e` between a digit and a digit (or a signed one).
fn has_exponent(text: &str) -> bool {
    let characters: Vec<char> = text.chars().collect();
    characters.iter().enumerate().any(|(index, character)| {
        let before = index.checked_sub(1).map(|i| characters[i]);
        let mut after = characters[index + 1..].iter().copied();
        let next = match after.next() {
            Some('+' | '-') => after.next(),
            other => other,
        };
        matches!(character, 'e' | 'E')
            && before.is_some_and(|c| c.is_ascii_digit() || c == '.' || c == ',')
            && next.is_some_and(|c| c.is_ascii_digit())
    })
}

fn all_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// `\d{1,3}(\.\d{3})+` with a non-zero first digit.
fn is_canonical_grouping(text: &str) -> bool {
    let mut groups = text.split('.');
    let first = groups.next().unwrap_or("");
    if !all_digits(first) || first.len() > 3 || first.starts_with('0') {
        return false;
    }
    let mut following = 0;
    for group in groups {
        if group.len() != 3 || !all_digits(group) {
            return false;
        }
        following += 1;
    }
    following >= 1
}

/// Builds the value from validated digit strings and applies the cap.
fn finish(
    negative: bool,
    integer_digits: &str,
    fraction_digits: &str,
    read_dot_as_thousands: bool,
) -> Result<ParsedAmount, AmountError> {
    let significant = integer_digits.trim_start_matches('0');
    if significant.len() > MAX_INTEGER_DIGITS {
        return Err(AmountError::OutOfScale);
    }
    let integer = if significant.is_empty() {
        "0"
    } else {
        significant
    };
    let cleaned = if fraction_digits.is_empty() {
        integer.to_string()
    } else {
        format!("{integer}.{fraction_digits}")
    };
    let value: f64 = cleaned.parse().map_err(|_| AmountError::NotANumber)?;
    if !value.is_finite() || value >= AMOUNT_CAP {
        return Err(AmountError::OutOfScale);
    }
    // Never -0.0: a typed "-0" is zero.
    let value = if negative && value != 0.0 {
        -value
    } else {
        value
    };
    Ok(ParsedAmount {
        value,
        read_dot_as_thousands,
    })
}

/// Rules 2 and 5: digits, a decimal mark, one or two digits.
fn finish_decimal(
    negative: bool,
    integer_digits: &str,
    fraction_digits: &str,
) -> Result<ParsedAmount, AmountError> {
    if fraction_digits.len() > MAX_DECIMALS {
        return Err(AmountError::TooManyDecimals);
    }
    finish(negative, integer_digits, fraction_digits, false)
}

/// Reads an amount typed in the form. See the module documentation for the
/// grammar. Never panics, whatever the input.
pub fn parse_amount(raw: &str) -> Result<ParsedAmount, AmountError> {
    let text = raw.trim_matches(|character: char| character.is_ascii_whitespace());
    if text.is_empty() {
        return Err(AmountError::Empty);
    }

    // Words that `f64::parse` would accept.
    let unsigned = text.trim_start_matches(['-', '+']).to_ascii_lowercase();
    if ["inf", "infinity", "nan"].contains(&unsigned.as_str()) {
        return Err(AmountError::NotANumber);
    }
    if text
        .chars()
        .any(|character| matches!(character, '€' | '$' | '£' | '¥'))
    {
        return Err(AmountError::CurrencySymbol);
    }
    // The problem named first is the one that matters most: what cannot be
    // seen, then the sign (losing it turns a loss into a profit), then words.
    if text.chars().any(is_invisible) {
        return Err(AmountError::InvisibleCharacter);
    }
    if has_dash_for_cents(text) {
        return Err(AmountError::DashForCents);
    }
    if text.chars().any(is_negative_notation) {
        return Err(AmountError::NegativeNotation);
    }
    if has_exponent(text) {
        return Err(AmountError::Exponent);
    }
    if text.chars().any(char::is_alphabetic) {
        return Err(AmountError::Letters);
    }
    for character in text.chars() {
        match character {
            '0'..='9' | '.' | ',' | '-' => {}
            '+' => return Err(AmountError::PlusSign),
            '\'' | '’' | '`' => return Err(AmountError::Apostrophe),
            other if other.is_whitespace() => return Err(AmountError::InnerSpace),
            other => return Err(AmountError::InvalidCharacter(other)),
        }
    }

    // From here on the text is ASCII: digits, dots, commas, minus signs.
    let (negative, body) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    if body.is_empty() {
        return Err(AmountError::LoneMinus);
    }
    if body.contains('-') {
        return Err(AmountError::MisplacedMinus);
    }

    let dots = body.matches('.').count();
    match body.matches(',').count() {
        0 => match dots {
            // Rule 1.
            0 => finish(negative, body, "", false),
            1 => {
                if is_canonical_grouping(body) {
                    // Rule 4: the ambiguous form, read the Italian way and reported.
                    finish(negative, &body.replace('.', ""), "", true)
                } else {
                    // Rule 5: decimal point.
                    let (integer, fraction) = body.split_once('.').unwrap_or((body, ""));
                    if integer.is_empty() || fraction.is_empty() {
                        return Err(AmountError::MissingDigits);
                    }
                    finish_decimal(negative, integer, fraction)
                }
            }
            // Rule 3.
            _ => {
                if is_canonical_grouping(body) {
                    finish(negative, &body.replace('.', ""), "", false)
                } else {
                    Err(AmountError::BadGrouping)
                }
            }
        },
        // Rule 2.
        1 => {
            let (integer, fraction) = body.split_once(',').unwrap_or((body, ""));
            if fraction.contains('.') {
                return Err(AmountError::EnglishNotation);
            }
            if integer.is_empty() || fraction.is_empty() {
                return Err(AmountError::MissingDigits);
            }
            if integer.contains('.') {
                if !is_canonical_grouping(integer) {
                    return Err(AmountError::BadGrouping);
                }
                finish_decimal(negative, &integer.replace('.', ""), fraction)
            } else {
                // The form of an English thousands grouping: never guessed.
                if is_canonical_grouping(&format!("{integer}.{fraction}")) {
                    if let (Ok(thousands), Ok(units)) = (integer.parse(), fraction.parse()) {
                        return Err(AmountError::AmbiguousComma {
                            negative,
                            thousands,
                            units,
                        });
                    }
                }
                finish_decimal(negative, integer, fraction)
            }
        }
        _ => Err(AmountError::MultipleCommas),
    }
}

/// Amount in euro, Italian notation, two decimals: `4170000.0` →
/// `4.170.000,00`; `-1234.5` → `-1.234,50`. See [`format_decimal_it`].
pub fn format_amount_it(value: f64) -> String {
    format_decimal_it(value, 2)
}

/// Number in Italian notation with `decimals` decimals and thousands grouping
/// on the integer part: `2.5` with 4 → `2,5000`.
///
/// Rounding is half away from zero on the shortest decimal form of the `f64`
/// (the one `{}` prints), so `1.005` gives `1,01` as an accountant expects,
/// although the binary value is slightly below 1.005. Never `-0,00`. A value
/// that is not finite gives `n.d.`.
pub fn format_decimal_it(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return "n.d.".to_string();
    }
    // `Display` for f64 never uses exponent notation.
    let shortest = format!("{}", value.abs());
    let (integer, fraction) = shortest.split_once('.').unwrap_or((shortest.as_str(), ""));

    // Digits of integer part + kept decimals, then decimal rounding on them.
    let mut digits: Vec<u8> = integer.bytes().collect();
    let integer_len = digits.len();
    let mut kept: Vec<u8> = fraction.bytes().take(decimals).collect();
    kept.resize(decimals, b'0');
    digits.extend_from_slice(&kept);
    let round_up = fraction
        .as_bytes()
        .get(decimals)
        .is_some_and(|digit| *digit >= b'5');
    let mut integer_len = integer_len;
    if round_up {
        let mut index = digits.len();
        loop {
            if index == 0 {
                digits.insert(0, b'1');
                integer_len += 1;
                break;
            }
            index -= 1;
            if digits[index] == b'9' {
                digits[index] = b'0';
            } else {
                digits[index] += 1;
                break;
            }
        }
    }

    let negative = value < 0.0 && digits.iter().any(|digit| *digit != b'0');
    let (integer_digits, fraction_digits) = digits.split_at(integer_len);
    let mut text = String::new();
    if negative {
        text.push('-');
    }
    for (index, digit) in integer_digits.iter().enumerate() {
        if index > 0 && (integer_digits.len() - index) % 3 == 0 {
            text.push('.');
        }
        text.push(*digit as char);
    }
    if decimals > 0 {
        text.push(',');
        text.extend(fraction_digits.iter().map(|digit| *digit as char));
    }
    text
}

#[cfg(test)]
mod tests {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    use super::super::property_tests::{Rng, SEED};
    use super::AmountError as E;
    use super::*;

    /// Value and `read_dot_as_thousands`, or the error kind.
    type Reading = Result<(f64, bool), AmountError>;

    fn ok(value: f64) -> Reading {
        Ok((value, false))
    }

    fn thousands(value: f64) -> Reading {
        Ok((value, true))
    }

    fn ambiguous(negative: bool, thousands: u16, units: u16) -> AmountError {
        E::AmbiguousComma {
            negative,
            thousands,
            units,
        }
    }

    fn read(text: &str) -> Reading {
        parse_amount(text).map(|amount| (amount.value, amount.read_dot_as_thousands))
    }

    #[test]
    fn table_of_inputs() {
        let long_digits = "7".repeat(10_000);
        let long_zeros = format!("{}1", "0".repeat(10_000));
        let table: Vec<(&str, Reading)> = vec![
            // Rule 1: digits only.
            ("0", ok(0.0)),
            ("-0", ok(0.0)),
            ("000", ok(0.0)),
            ("1234", ok(1234.0)),
            ("007", ok(7.0)),
            ("-250000", ok(-250_000.0)),
            ("999999999999999", ok(999_999_999_999_999.0)),
            (long_zeros.as_str(), ok(1.0)),
            // Rule 2: Italian decimal.
            ("1234,56", ok(1234.56)),
            ("1.234,56", ok(1234.56)),
            ("0,5", ok(0.5)),
            ("12,34", ok(12.34)),
            ("1,23", ok(1.23)),
            ("0,50", ok(0.5)),
            ("-1.234,56", ok(-1234.56)),
            ("1.000.000,00", ok(1_000_000.0)),
            ("-0,00", ok(0.0)),
            // Rule 3: two or more dots.
            ("1.234.567", ok(1_234_567.0)),
            ("-12.345.678", ok(-12_345_678.0)),
            // Rule 4: one dot in canonical grouping, reported.
            ("1.234", thousands(1234.0)),
            ("12.345", thousands(12_345.0)),
            ("150.000", thousands(150_000.0)),
            ("1.000", thousands(1000.0)),
            ("999.999", thousands(999_999.0)),
            ("-1.234", thousands(-1234.0)),
            // Rule 5: decimal point.
            ("1234.56", ok(1234.56)),
            ("0.5", ok(0.5)),
            ("12.5", ok(12.5)),
            ("1000.5", ok(1000.5)),
            ("0.50", ok(0.5)),
            ("01.23", ok(1.23)),
            // Whitespace around the text.
            ("  1234,56  ", ok(1234.56)),
            ("\t1.234\t", thousands(1234.0)),
            (" -5 \r\n", ok(-5.0)),
            // Rule 6: errors.
            ("", Err(E::Empty)),
            ("   ", Err(E::Empty)),
            ("1,234,567", Err(E::MultipleCommas)),
            ("1,2,3", Err(E::MultipleCommas)),
            ("1.2.3", Err(E::BadGrouping)),
            ("1.23.456", Err(E::BadGrouping)),
            ("1.234.56", Err(E::BadGrouping)),
            ("1.2345,6", Err(E::BadGrouping)),
            ("0.123.456", Err(E::BadGrouping)),
            ("1,234.56", Err(E::EnglishNotation)),
            // More than two decimals: never a value, whatever the mark.
            ("0,500", Err(E::TooManyDecimals)),
            ("0.500", Err(E::TooManyDecimals)),
            ("1234.567", Err(E::TooManyDecimals)),
            ("1234,567", Err(E::TooManyDecimals)),
            ("1.234,567", Err(E::TooManyDecimals)),
            ("01.234", Err(E::TooManyDecimals)),
            ("01,234", Err(E::TooManyDecimals)),
            ("1.2345", Err(E::TooManyDecimals)),
            ("1,2345", Err(E::TooManyDecimals)),
            ("12.3456", Err(E::TooManyDecimals)),
            ("1,000000", Err(E::TooManyDecimals)),
            // The form of an English thousands grouping.
            ("1,234", Err(ambiguous(false, 1, 234))),
            ("150,000", Err(ambiguous(false, 150, 0))),
            ("-12,345", Err(ambiguous(true, 12, 345))),
            ("1e308", Err(E::Exponent)),
            ("1e5", Err(E::Exponent)),
            ("1,5E3", Err(E::Exponent)),
            ("1e-5", Err(E::Exponent)),
            // Letters, also when a space or a digit comes first.
            ("0x10", Err(E::Letters)),
            ("abc", Err(E::Letters)),
            ("n.d.", Err(E::Letters)),
            ("1.234 euro", Err(E::Letters)),
            ("1234euro", Err(E::Letters)),
            ("EUR 1.234", Err(E::Letters)),
            ("1.234,00 D", Err(E::Letters)),
            // Negatives as printed in accounts.
            ("(1.234)", Err(E::NegativeNotation)),
            ("(1.234,56)", Err(E::NegativeNotation)),
            ("( 1.234 )", Err(E::NegativeNotation)),
            ("\u{2212}1.234", Err(E::NegativeNotation)),
            ("\u{2013}1.234", Err(E::NegativeNotation)),
            ("\u{2013} 1.234,56", Err(E::NegativeNotation)),
            ("(1.234) euro", Err(E::NegativeNotation)),
            // A dash in place of the cents.
            ("1.234,-", Err(E::DashForCents)),
            ("1.234,--", Err(E::DashForCents)),
            ("1.234,\u{2013}", Err(E::DashForCents)),
            ("1.234,=", Err(E::DashForCents)),
            ("1.234-", Err(E::MisplacedMinus)),
            ("1.234,56-", Err(E::MisplacedMinus)),
            // Invisible characters.
            ("\u{200b}1.234", Err(E::InvisibleCharacter)),
            ("1.234\u{feff}", Err(E::InvisibleCharacter)),
            ("1\u{0}2", Err(E::InvisibleCharacter)),
            ("1234%", Err(E::InvalidCharacter('%'))),
            ("=1234", Err(E::InvalidCharacter('='))),
            ("١٢٣", Err(E::InvalidCharacter('١'))),
            ("NaN", Err(E::NotANumber)),
            ("inf", Err(E::NotANumber)),
            ("-inf", Err(E::NotANumber)),
            ("Infinity", Err(E::NotANumber)),
            ("+5", Err(E::PlusSign)),
            ("€ 100", Err(E::CurrencySymbol)),
            ("100 €", Err(E::CurrencySymbol)),
            ("$100", Err(E::CurrencySymbol)),
            ("1 234", Err(E::InnerSpace)),
            ("1\u{a0}234", Err(E::InnerSpace)),
            ("1'234", Err(E::Apostrophe)),
            ("--1", Err(E::MisplacedMinus)),
            ("1-2", Err(E::MisplacedMinus)),
            ("-", Err(E::LoneMinus)),
            (".5", Err(E::MissingDigits)),
            ("5.", Err(E::MissingDigits)),
            (",5", Err(E::MissingDigits)),
            ("5,", Err(E::MissingDigits)),
            ("1000000000000000", Err(E::OutOfScale)),
            ("999999999999999,99", Err(E::OutOfScale)),
            (long_digits.as_str(), Err(E::OutOfScale)),
        ];
        assert!(table.len() >= 40);
        for (text, expected) in &table {
            let shown: String = text.chars().take(40).collect();
            assert_eq!(read(text), *expected, "input {shown:?}");
        }
    }

    #[test]
    fn zero_is_never_negative() {
        for text in ["-0", "-0,00", "-000", "-0.0"] {
            let value = parse_amount(text).unwrap().value;
            assert!(value == 0.0 && value.is_sign_positive(), "{text}");
        }
    }

    #[test]
    fn decimal_comma_gives_the_same_f64_as_the_old_parser() {
        for text in ["1234,56", "0,1", "999999,99", "12,34", "1234.56", "10.5"] {
            let old: f64 = text.replace(',', ".").parse().unwrap();
            assert_eq!(parse_amount(text).unwrap().value, old, "{text}");
        }
    }

    #[test]
    fn every_error_says_what_is_wrong_and_how_to_write_it() {
        let errors = [
            E::Empty,
            E::MultipleCommas,
            E::BadGrouping,
            E::TooManyDecimals,
            ambiguous(false, 1, 234),
            E::EnglishNotation,
            E::Exponent,
            E::NotANumber,
            E::PlusSign,
            E::CurrencySymbol,
            E::InnerSpace,
            E::Apostrophe,
            E::MisplacedMinus,
            E::LoneMinus,
            E::NegativeNotation,
            E::DashForCents,
            E::MissingDigits,
            E::Letters,
            E::InvisibleCharacter,
            E::InvalidCharacter('%'),
            E::OutOfScale,
        ];
        let mut seen = std::collections::BTreeSet::new();
        for error in errors {
            let message = error.message_it();
            assert!(message.starts_with("Valore non valido: "), "{message}");
            assert!(
                message.chars().any(|c| c.is_ascii_digit()),
                "no example: {message}"
            );
            assert!(message.len() < 200, "too long: {message}");
            assert!(seen.insert(message), "two errors share a message");
        }
        assert!(E::EnglishNotation
            .message_it()
            .contains("notazione anglosassone"));
        assert!(E::EnglishNotation.message_it().contains("scrivere 1234,56"));
        assert!(E::OutOfScale.message_it().contains("importo fuori scala"));
        assert_eq!(
            ambiguous(false, 1, 234).message_it(),
            "Valore non valido: «1,234» è ambiguo. Per le migliaia scrivere 1234 oppure 1.234; per un decimale usare al massimo due cifre (es. 1,23)."
        );
        // Zeros are kept and the sign is repeated in every example.
        assert_eq!(
            ambiguous(true, 150, 7).message_it(),
            "Valore non valido: «-150,007» è ambiguo. Per le migliaia scrivere -150007 oppure -150.007; per un decimale usare al massimo due cifre (es. -150,00)."
        );
        let general = E::InvalidCharacter('%').message_it();
        assert!(general.contains("«%»") && general.contains("segno meno"));
        assert!(E::NegativeNotation.message_it().contains("-1234,56"));
    }

    #[test]
    fn formats_amounts_in_italian_notation() {
        for (value, expected) in [
            (4_170_000.0, "4.170.000,00"),
            (-1234.5, "-1.234,50"),
            (0.0, "0,00"),
            (-0.0, "0,00"),
            (999.0, "999,00"),
            (1000.0, "1.000,00"),
            (0.5, "0,50"),
            (12.345, "12,35"),
            // Half away from zero on the decimal form.
            (0.005, "0,01"),
            (1.005, "1,01"),
            (-1.005, "-1,01"),
            (0.004, "0,00"),
            (-0.004, "0,00"),
            (-0.005, "-0,01"),
            (999_999.995, "1.000.000,00"),
            (0.995, "1,00"),
            (999_999_999_999_999.0, "999.999.999.999.999,00"),
        ] {
            assert_eq!(format_amount_it(value), expected, "{value}");
        }
    }

    #[test]
    fn formats_decimals_with_the_requested_precision() {
        assert_eq!(format_decimal_it(2.5, 4), "2,5000");
        assert_eq!(format_decimal_it(0.037_649_88, 4), "0,0376");
        assert_eq!(format_decimal_it(1_234.567_89, 4), "1.234,5679");
        assert_eq!(format_decimal_it(-0.000_04, 4), "0,0000");
        assert_eq!(format_decimal_it(1234.5, 0), "1.235");
        assert_eq!(format_decimal_it(0.4, 0), "0");
        assert_eq!(format_decimal_it(1e-9, 2), "0,00");
        assert_eq!(format_decimal_it(f64::NAN, 2), "n.d.");
        assert_eq!(format_decimal_it(f64::INFINITY, 2), "n.d.");
    }

    #[test]
    fn formatted_amounts_read_back() {
        for value in [
            0.0,
            0.01,
            -0.01,
            1234.56,
            -1234.5,
            4_170_000.0,
            999_999.99,
            1e12,
        ] {
            let text = format_amount_it(value);
            let parsed = parse_amount(&text).unwrap();
            assert_eq!(parsed.value, value, "{text}");
            assert!(!parsed.read_dot_as_thousands, "{text}");
        }
    }

    /// The formatted text of an amount in cents is its exact decimal form with
    /// a comma, so rule 2 reads it back to the same f64 and never reports it.
    #[test]
    fn property_format_then_parse_is_the_identity_on_cents() {
        for case in 0..5000u64 {
            let mut rng = Rng::for_case(0xA000_0000 + case);
            // Magnitudes from cents to just under 1e13 euro.
            let bound = 10u64.pow(1 + (case % 15) as u32);
            let cents = rng.below(2 * bound - 1) as i64 - (bound as i64 - 1);
            let value = cents as f64 / 100.0;
            let text = format_amount_it(value);
            let context = format!("seed {SEED:#x}, case {case}, value {value}, text {text}");
            assert!(text.contains(','), "{context}");
            let parsed = parse_amount(&text).unwrap_or_else(|error| panic!("{error:?}: {context}"));
            assert_eq!(
                (parsed.value * 100.0).round(),
                (value * 100.0).round(),
                "{context}"
            );
            assert_eq!(parsed.value, value, "{context}");
            assert!(!parsed.read_dot_as_thousands, "{context}");
        }
    }

    fn check_never_panics_and_stays_in_range(
        text: &str,
        context: &str,
    ) -> Result<ParsedAmount, AmountError> {
        let outcome = catch_unwind(AssertUnwindSafe(|| parse_amount(text)))
            .unwrap_or_else(|_| panic!("parse_amount panicked: {context}"));
        if let Ok(amount) = outcome {
            assert!(amount.value.is_finite(), "{context}");
            assert!(amount.value.abs() < AMOUNT_CAP, "{context}");
            assert!(
                !(amount.value == 0.0 && amount.value.is_sign_negative()),
                "-0: {context}"
            );
        }
        outcome
    }

    /// Strings over the characters a user is likely to type: no panic, any
    /// accepted value is finite and below the cap, and surrounding ASCII
    /// whitespace never changes the outcome (it is trimmed first).
    #[test]
    fn property_random_strings_over_the_amount_alphabet() {
        const ALPHABET: &[u8] = b"0123456789.,-+e ";
        let mut accepted = 0;
        for case in 0..20_000u64 {
            let mut rng = Rng::for_case(0xB000_0000 + case);
            let length = rng.below(13) as usize;
            let text: String = (0..length)
                .map(|_| {
                    // Digits twice as likely, so that many strings are accepted.
                    let index = if rng.chance(50) {
                        rng.below(10)
                    } else {
                        rng.below(ALPHABET.len() as u64)
                    };
                    ALPHABET[index as usize] as char
                })
                .collect();
            let context = format!("seed {SEED:#x}, case {case}, text {text:?}");
            let outcome = check_never_panics_and_stays_in_range(&text, &context);
            accepted += usize::from(outcome.is_ok());
            for padded in [
                format!("  {text}"),
                format!("{text}\t "),
                format!(" \t{text} \n"),
            ] {
                assert_eq!(
                    parse_amount(&padded),
                    outcome,
                    "padding changed the outcome: {context}"
                );
            }
        }
        assert!(
            accepted > 2000,
            "only {accepted} accepted strings: the property is too weak"
        );
    }

    /// Arbitrary bytes (read as UTF-8, lossily): no panic, same range rule.
    #[test]
    fn property_random_bytes() {
        for case in 0..20_000u64 {
            let mut rng = Rng::for_case(0xC000_0000 + case);
            let length = rng.below(17) as usize;
            let bytes: Vec<u8> = (0..length).map(|_| rng.below(256) as u8).collect();
            let text = String::from_utf8_lossy(&bytes);
            let context = format!("seed {SEED:#x}, case {case}, bytes {bytes:?}");
            let _ = check_never_panics_and_stays_in_range(&text, &context);
        }
    }

    /// Every accepted text has one reading: an independent re-reading of the
    /// accepted strings agrees with the parser.
    #[test]
    fn property_accepted_strings_agree_with_an_independent_reading() {
        for case in 0..20_000u64 {
            let mut rng = Rng::for_case(0xD000_0000 + case);
            let length = 1 + rng.below(10) as usize;
            let text: String = (0..length)
                .map(|_| b"0123456789.,"[rng.below(12) as usize] as char)
                .collect();
            let Ok(amount) = parse_amount(&text) else {
                continue;
            };
            let context = format!("seed {SEED:#x}, case {case}, text {text:?}");
            // Reference: with a comma, dots are separators and the comma is the
            // decimal mark; without, the flag says how the single dot was read.
            let reference: f64 = if text.contains(',') {
                text.replace('.', "").replace(',', ".").parse().unwrap()
            } else if amount.read_dot_as_thousands || text.matches('.').count() >= 2 {
                text.replace('.', "").parse().unwrap()
            } else {
                text.parse().unwrap()
            };
            assert_eq!(amount.value, reference, "{context}");
            // Never more decimals than the pages show.
            let decimals = match text.split_once(',') {
                Some((_, fraction)) => fraction.len(),
                None if amount.read_dot_as_thousands || text.matches('.').count() != 1 => 0,
                None => text.split('.').nth(1).unwrap().len(),
            };
            assert!(decimals <= 2, "{decimals} decimals: {context}");
            assert_eq!(
                amount.read_dot_as_thousands,
                !text.contains(',')
                    && text.matches('.').count() == 1
                    && is_canonical_grouping(&text),
                "{context}"
            );
        }
    }

    /// Three or more digits after a comma are never a value; after a dot they
    /// are one only in the reported thousands form.
    #[test]
    fn property_three_or_more_decimals_are_never_accepted_silently() {
        for case in 0..5000u64 {
            let mut rng = Rng::for_case(0xE000_0000 + case);
            let mut digits = |length: u64| -> String {
                (0..length)
                    .map(|_| b"0123456789"[rng.below(10) as usize] as char)
                    .collect()
            };
            let integer = digits(1 + case % 6);
            let fraction = digits(3 + case % 4);
            let comma = format!("{integer},{fraction}");
            assert!(
                matches!(
                    parse_amount(&comma),
                    Err(E::TooManyDecimals | E::AmbiguousComma { .. })
                ),
                "{comma}"
            );
            let dot = format!("{integer}.{fraction}");
            match parse_amount(&dot) {
                Ok(amount) => assert!(amount.read_dot_as_thousands, "{dot}"),
                Err(error) => assert_eq!(error, E::TooManyDecimals, "{dot}"),
            }
        }
    }
}
