/// Returns `true` when `value` reads the same forwards and backwards.
///
/// The comparison is case-insensitive and ignores non-alphanumeric
/// characters, so phrases such as "A man, a plan, a canal: Panama" are
/// considered palindromes.
pub fn is_palindrome(value: &str) -> bool {
    let normalized: Vec<char> = value
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(|character| character.to_lowercase())
        .collect();

    normalized
        .iter()
        .zip(normalized.iter().rev())
        .all(|(left, right)| left == right)
}

#[cfg(test)]
mod tests {
    use super::is_palindrome;

    #[test]
    fn identifies_simple_palindrome() {
        assert!(is_palindrome("racecar"));
    }

    #[test]
    fn ignores_case_and_punctuation() {
        assert!(is_palindrome("A man, a plan, a canal: Panama"));
    }

    #[test]
    fn rejects_non_palindrome() {
        assert!(!is_palindrome("palindrome"));
    }

    #[test]
    fn treats_empty_string_as_palindrome() {
        assert!(is_palindrome(""));
    }
}
