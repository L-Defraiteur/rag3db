//! **`option-ext`, rewritten under MIT** (essai T0, 5 December 2026). The crate on crates.io is MPL-2.0 and ends up in
//! the shell's binary through `dirs-sys` ← `dirs` ← `tauri` and `wry`; the agreed rule admits MPL at build only. This
//! rewrite is written from the trait's signatures alone (its implementation was not read): each method does what its
//! name says on `Option`, the arguments of `map_or2` and `map_or_else2` in the order their signatures give.
//!
//! SPDX-License-Identifier: MIT

/// Extensions of `Option`.
pub trait OptionExt<T> {
    /// Whether the option holds a value equal to `x`.
    #[must_use]
    fn contains<U>(&self, x: &U) -> bool
    where
        U: PartialEq<T>;

    /// `map_or`, the function first and the default after.
    #[must_use]
    fn map_or2<U, F: FnOnce(T) -> U>(self, f: F, default: U) -> U;

    /// `map_or_else`, the function first and the default's maker after.
    #[must_use]
    fn map_or_else2<U, F: FnOnce(T) -> U, D: FnOnce() -> U>(self, f: F, default: D) -> U;
}

impl<T> OptionExt<T> for Option<T> {
    fn contains<U>(&self, x: &U) -> bool
    where
        U: PartialEq<T>,
    {
        match self {
            Some(v) => x == v,
            None => false,
        }
    }

    fn map_or2<U, F: FnOnce(T) -> U>(self, f: F, default: U) -> U {
        self.map_or(default, f)
    }

    fn map_or_else2<U, F: FnOnce(T) -> U, D: FnOnce() -> U>(self, f: F, default: D) -> U {
        self.map_or_else(default, f)
    }
}

#[cfg(test)]
mod tests {
    use super::OptionExt;

    #[test]
    fn each_method_does_what_its_name_says_on_option() {
        assert!(Some(3).contains(&3) && !Some(3).contains(&4) && !None::<i32>.contains(&3));
        assert_eq!((Some(2).map_or2(|v| v * 10, 0), None::<i32>.map_or2(|v| v * 10, 7)), (20, 7));
        assert_eq!((Some(2).map_or_else2(|v| v + 1, || 0), None::<i32>.map_or_else2(|v| v + 1, || 9)), (3, 9));
    }
}
