pub fn sequential_search<'a>(
    needle: &str,
    haystack: &'a str,
) -> impl Iterator<Item = (usize, &'a str)> {
    haystack
        .lines()
        .enumerate()
        .filter(move |(_, s)| s.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_finds_single_string() {
        assert_eq!(
            sequential_search("searchstring", "searchstring\n").collect::<Vec<_>>(),
            [(0, "searchstring")],
        );
    }

    #[test]
    fn test_finds_single_nothing() {
        assert_eq!(
            sequential_search("searchstring", "").collect::<Vec<_>>(),
            [],
        );
    }

    #[test]
    fn test_finds_multiple_strings() {
        assert_eq!(
            sequential_search(
                "searchstring",
                "searchstring\nsearch\nstring\nsearchstring\n"
            )
            .collect::<Vec<_>>(),
            [(0, "searchstring"), (3, "searchstring")],
        );
    }

    #[test]
    fn test_finds_at_line_boundaries() {
        assert_eq!(
            sequential_search(
                "searchstring",
                "searchstring at the beginning\nsearch\nstring\na line that ends with searchstring\n"
            )
            .collect::<Vec<_>>(),
            [
                (0, "searchstring at the beginning"),
                (3, "a line that ends with searchstring"),
            ],
        );
    }

    #[test]
    fn test_finds_empty_strings() {
        assert_eq!(
            sequential_search("", "searchstring\nsearch\nstring\nsearchstring\n")
                .collect::<Vec<_>>(),
            [
                (0, "searchstring"),
                (1, "search"),
                (2, "string"),
                (3, "searchstring"),
            ],
        );
    }

    #[test]
    fn test_query_larger_than_content() {
        assert_eq!(
            sequential_search("searchstring", "search").collect::<Vec<_>>(),
            [],
        );
    }

    #[test]
    fn test_empty_query_for_empty_contents() {
        assert_eq!(sequential_search("", "").collect::<Vec<_>>(), [],);
    }

    #[test]
    fn test_cross_platform_line_split() {
        assert_eq!(
            sequential_search(
                "searchstring",
                "searchstring\r\nsearch\r\nstring\r\nsearchstring\r\n"
            )
            .collect::<Vec<_>>(),
            [(0, "searchstring"), (3, "searchstring")],
        );
    }

    #[test]
    fn test_search_multi_byte_unicode() {
        assert_eq!(
            sequential_search("é", "\u{0065}\u{0301}").collect::<Vec<_>>(),
            [(0, "é")],
        );
    }

    #[test]
    fn test_no_unicode_normalization() {
        assert_eq!(
            sequential_search(
                "\u{00E9}",         // precomposed é
                "\u{0065}\u{0301}"  // decomposed é
            )
            .collect::<Vec<_>>(),
            [],
        );
    }
}
