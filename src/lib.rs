pub fn sequential_materializing_search<'a>(
    needle: &str,
    haystack: &'a str,
) -> impl Iterator<Item = (usize, &'a str)> {
    haystack
        .split("\n")
        .enumerate()
        .filter(move |(_, s)| s.contains(&needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_finds_single_string() {
        assert_eq!(
            sequential_materializing_search("searchstring", "searchstring\n").collect::<Vec<_>>(),
            [(0, "searchstring")],
        );
    }

    #[test]
    fn test_finds_single_nothing() {
        assert_eq!(
            sequential_materializing_search("searchstring", "").collect::<Vec<_>>(),
            [],
        );
    }

    #[test]
    fn test_finds_multiple_strings() {
        assert_eq!(
            sequential_materializing_search(
                "searchstring",
                "searchstring\nsearch\nstring\nsearchstring\n"
            )
            .collect::<Vec<_>>(),
            [(0, "searchstring"), (3, "searchstring")],
        );
    }

    #[test]
    fn test_finds_empty_strings() {
        assert_eq!(
            sequential_materializing_search("", "searchstring\nsearch\nstring\nsearchstring\n")
                .collect::<Vec<_>>(),
            [
                (0, "searchstring"),
                (1, "search"),
                (2, "string"),
                (3, "searchstring"),
                (4, "")
            ],
        );
    }

    #[test]
    fn test_empty_query_for_empty_contents() {
        assert_eq!(
            sequential_materializing_search("", "").collect::<Vec<_>>(),
            [(0, ""),],
        );
    }

    #[test]
    fn test_split_only_by_unix_endline() {
        assert_eq!(
            sequential_materializing_search(
                "searchstring",
                "searchstring\r\nsearch\r\nstring\r\nsearchstring\r\n"
            )
            .collect::<Vec<_>>(),
            [(0, "searchstring\r"), (3, "searchstring\r")],
        );
    }

    #[test]
    fn test_search_multi_byte_unicode() {
        assert_eq!(
            sequential_materializing_search("é", "\u{0065}\u{0301}").collect::<Vec<_>>(),
            [(0, "é")],
        );
    }
}
