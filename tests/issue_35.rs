macro_rules! test_unsigned {
    ($name:ident) => {
        #[test]
        fn $name() {
            let half: $name = 1 << (<$name>::BITS - 1);
            assert_eq!(rounded_div::$name(half, half + 1), 1);
            assert_eq!(rounded_div::$name($name::MAX - 1, $name::MAX), 1);
        }
    };
}

test_unsigned!(u8);
test_unsigned!(u16);
test_unsigned!(u32);
test_unsigned!(u64);
test_unsigned!(u128);
test_unsigned!(usize);

/// Link: <https://github.com/KSXGitHub/rounded-div/pull/35>
#[test]
fn issue_35() {
    assert_eq!(rounded_div::u32(58, 4), 15);
    assert_eq!(rounded_div::u32(u32::MAX / 2, u32::MAX - 1), 1);
}
