//! Dimensions a variable may not have, as `netCDF4` 1.7.5 refuses them.

use super::{ErrorKind, file, read_header};

#[test]
fn only_the_first_dimension_of_a_variable_is_unlimited() {
    // Two dimensions of length 0, the unlimited one: `netCDF4` 1.7.5 refuses `v(a, b)` with this
    // message (roadmap 1.9.1403, Neon's issue #2046).
    let words = |values: &[u32]| -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect()
    };
    let mut bytes = b"CDF\x01".to_vec();
    bytes.extend(words(&[2, 10, 2, 1]));
    bytes.extend(b"a\0\0\0\0\0\0\0\0\0\0\x01b\0\0\0\0\0\0\0");
    bytes.extend(words(&[0, 0, 11, 1, 1]));
    bytes.extend(b"v\0\0\0");
    bytes.extend(words(&[2, 0, 1, 0, 0, 6, 8, 100]));
    bytes.extend([0; 32]);
    let path = file("two-unlimited", &bytes);
    let failure = read_header(&path).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::InvalidData);
    assert_eq!(failure.strerror, "NetCDF: NC_UNLIMITED in the wrong index");
}
