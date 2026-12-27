use core::hash::{BuildHasher, Hasher};

#[test]
fn usize_matches_native_width() {
    let state = foldhash::fast::FixedState::default();
    let mut actual = state.build_hasher();
    let mut expected = state.build_hasher();
    for value in [1usize, 42, usize::MAX] {
        actual.write_usize(value);
        #[cfg(target_pointer_width = "16")]
        expected.write_u16(value as u16);
        #[cfg(target_pointer_width = "32")]
        expected.write_u32(value as u32);
        #[cfg(target_pointer_width = "64")]
        expected.write_u64(value as u64);
        assert_eq!(actual.finish(), expected.finish());
    }
}
