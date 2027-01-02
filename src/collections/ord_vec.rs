use std::{
    cmp::Ordering::{self, *},
    ops::{Deref, RangeBounds},
    range::Range,
};

mod private {
    use std::ops::{Deref, DerefMut};

    #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct OrdVecInner<T>(Vec<T>);

    impl<T: std::fmt::Debug> std::fmt::Debug for OrdVecInner<T> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            (**self).fmt(f)
        }
    }

    impl<T> Deref for OrdVecInner<T> {
        type Target = Vec<T>;

        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl<T> OrdVecInner<T> {
        pub const fn new() -> Self {
            Self(Vec::new())
        }

        pub fn with_capacity(capacity: usize) -> Self {
            Self(Vec::with_capacity(capacity))
        }

        /// # Safety
        /// Caller must ensure `vec` is sorted
        pub const unsafe fn from_unchecked(vec: Vec<T>) -> Self
        where
            T: [const] Ord,
        {
            const_assert_sorted(vec.as_slice());
            Self(vec)
        }

        pub const fn as_slice(&self) -> &[T] {
            self.0.as_slice()
        }

        pub const fn inner_mut(&mut self) -> OrdMut<'_, T>
        where
            T: Ord,
        {
            OrdMut(&mut self.0)
        }

        pub fn into_inner(self) -> Vec<T> {
            self.0
        }
    }

    const fn const_assert_sorted<T>(slice: &[T])
    where
        T: [const] Ord,
    {
        let mut i = 1;
        while i < slice.len() {
            debug_assert!(slice[i - 1] <= slice[i]);
            i += 1;
        }
    }

    /// Panics if the referenced Vec is unsorted when the borrow ends, unless [`Self::drop_unchecked`] is called.
    pub struct OrdMut<'a, T: Ord>(&'a mut Vec<T>);

    impl<T: Ord> Deref for OrdMut<'_, T> {
        type Target = Vec<T>;

        fn deref(&self) -> &Self::Target {
            self.0
        }
    }

    impl<T: Ord> DerefMut for OrdMut<'_, T> {
        fn deref_mut(&mut self) -> &mut Self::Target {
            self.0
        }
    }

    impl<T: Ord> Drop for OrdMut<'_, T> {
        fn drop(&mut self) {
            assert!(self.0.is_sorted());
        }
    }

    impl<'a, T: Ord> OrdMut<'a, T> {
        /// # Safety
        /// Caller must ensure `self` is sorted.
        pub const unsafe fn drop_unchecked(self)
        where
            T: [const] Ord,
        {
            const_assert_sorted(self.0.as_slice());
            std::mem::forget(self);
        }

        /// # Safety
        /// Caller must ensure `self` is sorted by the end of lifetime `'a`.
        pub const unsafe fn into_inner(self) -> &'a mut Vec<T> {
            // SAFETY: caller must uphold safety contract
            let res = unsafe { std::ptr::read(&raw const self.0) };
            std::mem::forget(self);
            res
        }

        pub fn borrowed<F>(&mut self, f: F)
        where
            F: FnOnce(&mut Vec<T>),
        {
            f(self.0)
        }
    }
}
use private::OrdVecInner;

/// Like [`std::collections::BTreeSet`], but it can contain duplicates.
/// Duplicates can be accessed by partition, rather than assuming only one match.
///
/// Duplicates are assumed to be interchangeable with each other,
/// so this will use `sort_unstable` instead of `sort`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OrdVec<T>(OrdVecInner<T>);

impl<T> Deref for OrdVec<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> AsRef<[T]> for OrdVec<T> {
    fn as_ref(&self) -> &[T] {
        self
    }
}

impl<T> Default for OrdVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Ord> Extend<T> for OrdVec<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        let mut inner = self.0.inner_mut();
        inner.extend(iter);
        inner.sort_unstable();
        // SAFETY: just sorted fully
        unsafe { inner.drop_unchecked() };
    }
}

impl<T: Ord> FromIterator<T> for OrdVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut vec = Vec::from_iter(iter);
        vec.sort_unstable();
        // SAFETY: just sorted
        Self(unsafe { OrdVecInner::from_unchecked(vec) })
    }
}

impl<T> IntoIterator for OrdVec<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_inner().into_iter()
    }
}

impl<'a, T> IntoIterator for &'a OrdVec<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<T: Ord, A: Into<Vec<T>>> From<A> for OrdVec<T> {
    fn from(value: A) -> Self {
        let mut vec = value.into();
        vec.sort_unstable();
        // SAFETY: just sorted
        Self(unsafe { OrdVecInner::from_unchecked(vec) })
    }
}

impl<T> OrdVec<T> {
    pub const fn new() -> Self {
        Self(OrdVecInner::new())
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self(OrdVecInner::with_capacity(capacity))
    }

    pub const fn as_slice(&self) -> &[T] {
        self.0.as_slice()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.into_iter()
    }

    pub fn get<I>(&self, index: I) -> Option<&I::Output>
    where
        I: std::slice::SliceIndex<[T]>,
    {
        self.0.get(index)
    }

    pub fn into_vec(self) -> Vec<T> {
        self.0.into_inner()
    }
}

impl<T: Ord> OrdVec<T> {
    /// The vec argument of `f` is guaranteed to be initially sorted,
    /// however there is no guarantee that it will remain sorted over the lifetime of `f`
    /// (`f` may mutate it in ways that disrupt order).
    ///
    /// Sorts after `f` returns.
    pub fn update<F>(&mut self, f: F)
    where
        F: FnOnce(&mut Vec<T>),
    {
        let mut inner = self.0.inner_mut();
        debug_assert!(inner.is_sorted());
        inner.borrowed(f);
        inner.sort_unstable();
        // SAFETY: just sorted
        unsafe { inner.drop_unchecked() };
    }

    /// The vec argument of `f` is guaranteed to be initially sorted,
    /// however there is no guarantee that it will remain sorted over the lifetime of `f`
    /// (`f` may mutate it in ways that disrupt order).
    ///
    /// # Panics
    /// This method may panic if the vec argument of `f` is not sorted at the time `f` returns.
    pub fn update_checked<F>(&mut self, f: F)
    where
        F: FnOnce(&mut Vec<T>),
    {
        debug_assert!(self.0.is_sorted());
        self.0.inner_mut().borrowed(f);
    }

    /// The vec argument of `f` is guaranteed to be initially sorted,
    /// however there is no guarantee that it will remain sorted over the lifetime of `f`
    /// (`f` may mutate it in ways that disrupt order).
    ///
    /// # Safety
    /// Caller must ensure vec argument of `f` is sorted at the time `f` returns.
    pub unsafe fn update_unchecked<F>(&mut self, f: F)
    where
        F: FnOnce(&mut Vec<T>),
    {
        let mut inner = self.0.inner_mut();
        debug_assert!(inner.is_sorted());
        inner.borrowed(f);
        // SAFETY: caller must uphold safety contract
        unsafe { inner.drop_unchecked() };
    }

    pub fn insert(&mut self, element: T) {
        let (Ok(index) | Err(index)) = self.0.binary_search(&element);
        let mut inner = self.0.inner_mut();
        inner.insert(index, element);
        // SAFETY: binary_search ensures insertions at `index` will keep the vec sorted
        unsafe { inner.drop_unchecked() };
    }

    pub fn append_vec(&mut self, other: &mut Vec<T>) {
        match other.len().cmp(&1) {
            Less => {}
            Equal => {
                self.insert(other.pop().unwrap());
            }
            Greater => {
                let mut inner = self.0.inner_mut();
                inner.append(other);
                inner.sort_unstable();
                // SAFETY: just sorted
                unsafe { inner.drop_unchecked() };
            }
        }
    }

    /// Range of elements that form a partition
    ///
    /// If the comparator function does not implement an order consistent with the sort order of this structure,
    /// the returned result is unspecified and meaningless.
    pub fn search(&self, x: &T) -> Range<usize> {
        self.search_by(|p| p.cmp(x))
    }

    /// Range of elements that form a partition
    ///
    /// If the comparator function does not implement an order consistent with the sort order of this structure,
    /// the returned result is unspecified and meaningless.
    pub fn search_by_range<R>(&self, range: &R) -> Range<usize>
    where
        R: RangeBounds<T>,
    {
        self.search_by_key_range(
            &(range.start_bound(), range.end_bound()),
            std::convert::identity,
        )
    }

    /// Range of elements that form a partition
    ///
    /// If the comparator function does not implement an order consistent with the sort order of this structure,
    /// the returned result is unspecified and meaningless.
    pub fn search_by<'a, F>(&'a self, mut f: F) -> Range<usize>
    where
        F: FnMut(&'a T) -> Ordering,
    {
        let slice = self.0.as_slice();

        // `partition_point` inlined due to lifetimes

        // index of the first element that is Greater
        let end = slice
            .binary_search_by(|x| if f(x).is_gt() { Less } else { Greater })
            .unwrap_or_else(|i| i);

        // index of the first element that is not Less
        let start = slice[..end]
            .binary_search_by(|x| if f(x).is_ge() { Less } else { Greater })
            .unwrap_or_else(|i| i);

        Range { start, end }
    }

    /// Range of elements that form a partition
    ///
    /// If the comparator function does not implement an order consistent with the sort order of this structure,
    /// the returned result is unspecified and meaningless.
    pub fn search_by_key<'a, B, F>(&'a self, b: &B, mut f: F) -> Range<usize>
    where
        F: FnMut(&'a T) -> B,
        B: 'a + Ord,
    {
        self.search_by(|k| f(k).cmp(b))
    }

    /// Range of elements that form a partition
    ///
    /// If the comparator function does not implement an order consistent with the sort order of this structure,
    /// the returned result is unspecified and meaningless.
    pub fn search_by_key_range<'a, R, B, F>(&'a self, range: &R, mut f: F) -> Range<usize>
    where
        F: FnMut(&'a T) -> B,
        B: PartialOrd,
        R: RangeBounds<B>,
    {
        fn cmp_range<T, R: RangeBounds<T>>(range: &R, item: &T) -> Ordering
        where
            T: PartialOrd,
        {
            use std::ops::Bound::*;
            let is_lt = match range.start_bound() {
                Included(start) => item < start,
                Excluded(start) => item <= start,
                Unbounded => false,
            };
            if is_lt {
                return Less;
            }
            let is_gt = match range.end_bound() {
                Included(end) => end < item,
                Excluded(end) => end <= item,
                Unbounded => false,
            };
            if is_gt { Greater } else { Equal }
        }

        self.search_by(|k| cmp_range(range, &f(k)))
    }

    /// There is no `get_mut_by` because modifying or rearranging elements could mean they would no longer be sorted.
    ///
    /// If the comparator function does not implement an order consistent with the sort order of this structure,
    /// the returned result is unspecified and meaningless.
    pub fn get_by<'a, F>(&'a self, f: F) -> &'a [T]
    where
        F: FnMut(&'a T) -> Ordering,
    {
        &self.0[self.search_by(f)]
    }

    pub fn retain<F>(&mut self, f: F)
    where
        F: FnMut(&T) -> bool,
    {
        let mut inner = self.0.inner_mut();
        inner.retain(f);
        // SAFETY: retain preserves order of kept elements
        unsafe { inner.drop_unchecked() };
    }

    /// If the comparator function does not implement an order consistent with the sort order of this structure,
    /// the returned result is unspecified and meaningless.
    #[must_use = "use `clear_by` instead if you aren't using the return"]
    pub fn drain_by<F>(&mut self, f: F) -> std::vec::Drain<'_, T>
    where
        F: FnMut(&T) -> Ordering,
    {
        let range = self.search_by(f);
        // SAFETY: drain does not allow the original vec to be mutated
        // TODO: REVIEW
        unsafe { self.0.inner_mut().into_inner() }.drain(range)
    }

    /// If the comparator function does not implement an order consistent with the sort order of this structure,
    /// the returned result is unspecified and meaningless.
    pub fn clear_by<F>(&mut self, f: F)
    where
        F: FnMut(&T) -> Ordering,
    {
        _ = self.drain_by(f);
    }
}
