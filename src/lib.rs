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
    fn finds_single_matching_string() {
        assert_eq!(
            sequential_search("searchstring", "searchstring\n").collect::<Vec<_>>(),
            [(0, "searchstring")],
        );
    }

    #[test]
    fn returns_nothing_when_content_is_missing() {
        assert_eq!(
            sequential_search("searchstring", "").collect::<Vec<_>>(),
            [],
        );
    }

    #[test]
    fn finds_multiple_matching_strings() {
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
    fn finds_strings_at_line_boundaries() {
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
    fn finds_query_inside_of_other_words() {
        assert_eq!(
            sequential_search(
                "searchstring",
                "longersearchstring\nsearch\nstring\nendswithsearchstring\n"
            )
            .collect::<Vec<_>>(),
            [(0, "longersearchstring"), (3, "endswithsearchstring")],
        );
    }

    #[test]
    fn returns_all_lines_when_query_is_empty() {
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
    fn returns_no_matches_when_query_is_longer_than_contents() {
        assert_eq!(
            sequential_search("searchstring", "search").collect::<Vec<_>>(),
            [],
        );
    }

    #[test]
    fn returns_no_matches_when_query_and_content_are_empty() {
        assert_eq!(sequential_search("", "").collect::<Vec<_>>(), [],);
    }

    #[test]
    fn handles_crlf_line_endings() {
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
    fn finds_multi_byte_unicode() {
        assert_eq!(
            sequential_search("é", "\u{0065}\u{0301}").collect::<Vec<_>>(),
            [(0, "é")],
        );
    }

    #[test]
    fn does_not_normalize_unicode() {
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
