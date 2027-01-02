// A ref's full name, as `for-each-ref` lists it.

// The full name of the ref `rev`: a remote's branch, `origin/main`, where it is no full name itself.
pub(super) fn full_ref(rev: &str) -> String {
    if rev.starts_with("refs/") {
        return rev.to_owned();
    }
    format!("refs/remotes/{rev}")
}

#[cfg(test)]
mod tests {
    // Catches the tools' branch asked by a name `for-each-ref` does not list, and the tools then said to follow nothing.
    #[test]
    fn a_remote_s_branch_is_read_by_its_full_name() {
        assert_eq!(super::full_ref("refs/heads/develop"), "refs/heads/develop");
        assert_eq!(super::full_ref("origin/main"), "refs/remotes/origin/main");
    }
}
