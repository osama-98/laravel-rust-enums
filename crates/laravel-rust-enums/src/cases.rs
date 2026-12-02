//! The [`Cases`] trait: list an enum's cases, look them up by value, and filter them.

use crate::wildcard;

/// An enum whose cases can be listed and looked up by value.
///
/// Derive it with `#[derive(Cases)]`. Each case's [value](Cases::value) is its serde name, so
/// it matches how Laravel's `#[derive(Enum)]` stores the case in the database and how
/// validation reads it from input. The derive also implements [`Display`](std::fmt::Display)
/// and [`AsRef<str>`] (both give the value) and [`FromStr`](std::str::FromStr).
///
/// ```
/// use laravel_enums::Cases;
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Cases)]
/// #[serde(rename_all = "snake_case")]
/// enum OrderStatus {
///     Pending,
///     InTransit,
///     Delivered,
/// }
///
/// assert_eq!(OrderStatus::values(), ["pending", "in_transit", "delivered"]);
/// assert_eq!(OrderStatus::InTransit.name(), "InTransit");
/// assert_eq!(OrderStatus::from_value("delivered"), Some(OrderStatus::Delivered));
/// assert_eq!(OrderStatus::starts_with("in"), [OrderStatus::InTransit]);
/// ```
pub trait Cases: Copy + 'static {
    /// Every case, in declaration order.
    const CASES: &'static [Self];

    /// The case's identifier, such as `"InTransit"`.
    fn name(&self) -> &'static str;

    /// The case's value: its serde name, such as `"in_transit"`.
    fn value(&self) -> &'static str;

    /// Every case, in declaration order.
    fn cases() -> &'static [Self] {
        Self::CASES
    }

    /// Every case's identifier.
    fn names() -> Vec<&'static str> {
        Self::CASES.iter().map(Self::name).collect()
    }

    /// Every case's value.
    fn values() -> Vec<&'static str> {
        Self::CASES.iter().map(Self::value).collect()
    }

    /// Every case as a `(value, name)` pair.
    fn pairs() -> Vec<(&'static str, &'static str)> {
        Self::CASES.iter().map(|case| (case.value(), case.name())).collect()
    }

    /// The case with the given value, or `None` when no case has it.
    fn from_value(value: &str) -> Option<Self> {
        Self::CASES.iter().copied().find(|case| case.value() == value)
    }

    /// Returns whether the case has the given value.
    fn is_value(&self, value: &str) -> bool {
        self.value() == value
    }

    /// Returns whether the case is one of the given cases or values.
    fn is_any<I>(&self, values: I) -> bool
    where
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        values.into_iter().any(|value| self.is_value(value.as_ref()))
    }

    /// Returns whether the case is none of the given cases or values.
    fn is_not_any<I>(&self, values: I) -> bool
    where
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        !self.is_any(values)
    }

    /// The cases with the given values, in declaration order.
    fn only<I>(values: I) -> Vec<Self>
    where
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        let values: Vec<I::Item> = values.into_iter().collect();
        filter::<Self>(|case| case.is_any(&values))
    }

    /// The cases without the given values, in declaration order.
    fn except<I>(values: I) -> Vec<Self>
    where
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        let values: Vec<I::Item> = values.into_iter().collect();
        filter::<Self>(|case| case.is_not_any(&values))
    }

    /// The cases whose value matches `pattern`, ignoring case. A `*` matches any run of
    /// characters.
    fn matching(pattern: &str) -> Vec<Self> {
        filter::<Self>(|case| wildcard::matches(pattern, case.value()))
    }

    /// The cases whose value doesn't match `pattern`, ignoring case.
    fn not_matching(pattern: &str) -> Vec<Self> {
        filter::<Self>(|case| !wildcard::matches(pattern, case.value()))
    }

    /// The cases whose value starts with `prefix`, ignoring case.
    fn starts_with(prefix: &str) -> Vec<Self> {
        Self::matching(&format!("{prefix}*"))
    }

    /// The cases whose value ends with `suffix`, ignoring case.
    fn ends_with(suffix: &str) -> Vec<Self> {
        Self::matching(&format!("*{suffix}"))
    }

    /// The cases whose value contains `needle`, ignoring case.
    fn contains(needle: &str) -> Vec<Self> {
        Self::matching(&format!("*{needle}*"))
    }

    /// A random case, or `None` when the enum has no cases.
    #[cfg(feature = "rand")]
    fn random() -> Option<Self> {
        use rand::seq::IndexedRandom;

        Self::CASES.choose(&mut rand::rng()).copied()
    }

    /// A random case other than the given cases or values, or `None` when none is left.
    #[cfg(feature = "rand")]
    fn random_except<I>(values: I) -> Option<Self>
    where
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        use rand::seq::IndexedRandom;

        Self::except(values).choose(&mut rand::rng()).copied()
    }
}

/// The error of parsing a string that isn't any of an enum's values.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{value}` is not a valid `{enum_name}` value")]
pub struct UnknownCase {
    enum_name: &'static str,
    value: String,
}

impl UnknownCase {
    /// The error for `value`, which isn't one of `T`'s values.
    pub fn new<T>(value: &str) -> Self {
        let path = std::any::type_name::<T>();
        Self {
            enum_name: path.rsplit("::").next().unwrap_or(path),
            value: value.to_owned(),
        }
    }

    /// The value that didn't match any case.
    pub fn value(&self) -> &str {
        &self.value
    }
}

/// The cases of `T` for which `keep` returns `true`, in declaration order.
fn filter<T: Cases>(keep: impl FnMut(&T) -> bool) -> Vec<T> {
    T::CASES.iter().copied().filter(keep).collect()
}
