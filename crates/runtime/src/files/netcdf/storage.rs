//! The layout of a `NetCDF` classic file for the `writing` module (decision 0047): each
//! variable's slot and fill value, where the C library `netCDF4` calls puts each variable.

use super::encoding::{encode, encode_header};
use super::{Header, Kind, Values, Variable};

/// The size of the buffers that stream a file: a megabyte, many records' worth for most files.
pub(super) const BUFFER: usize = 1 << 20;

/// The bytes of one slot of `variable` of `header`: its values' size padded to a multiple of
/// 4, or unpadded for the only record variable.
pub(super) fn slot(header: &Header, variable: &Variable) -> usize {
    let size = header
        .values(variable)
        .saturating_mul(variable.kind.size() as u64);
    let only = header.is_record(variable)
        && header
            .variables
            .iter()
            .filter(|other| header.is_record(other))
            .count()
            == 1;
    let size = if only {
        size
    } else {
        size.checked_next_multiple_of(4).unwrap_or(u64::MAX)
    };
    usize::try_from(size).unwrap_or(usize::MAX)
}

/// The big-endian bytes of `variable`'s fill value: its `_FillValue` attribute's, or the
/// type's default, as the C library fills.
pub(super) fn fill(variable: &Variable) -> Vec<u8> {
    let own = variable
        .attributes
        .iter()
        .find(|attribute| attribute.name == "_FillValue" && attribute.kind == variable.kind)
        .and_then(|attribute| match &attribute.values {
            Values::Numbers(numbers) => numbers.first().copied(),
            Values::Text(_) => None,
        });
    match own {
        Some(value) => encode(value, variable.kind),
        None => match variable.kind {
            Kind::Byte => vec![0x81],
            Kind::Char => vec![0],
            Kind::Short => vec![0x80, 0x01],
            Kind::Int => vec![0x80, 0, 0, 0x01],
            Kind::Float => vec![0x7C, 0xF0, 0, 0],
            Kind::Double => vec![0x47, 0x9E, 0, 0, 0, 0, 0, 0],
        },
    }
}

/// `header` with each variable's size and beginning set as the module's layout puts them: the
/// header, the fixed-size variables, then the records, each variable where the last one ends.
///
/// # Errors
///
/// `netCDF4`'s message when a variable is too large for the header's 32-bit sizes, or a
/// classic (CDF-1) file grows past its 32-bit offsets.
pub(super) fn laid_out(header: &Header) -> Result<Header, String> {
    let too_large = || "NetCDF: One or more variable sizes violate format constraints".to_owned();
    let mut laid = header.clone();
    let slots: Vec<usize> = laid
        .variables
        .iter()
        .map(|variable| slot(header, variable))
        .collect();
    for (variable, &size) in laid.variables.iter_mut().zip(&slots) {
        variable.size = (size as u64)
            .checked_next_multiple_of(4)
            .ok_or_else(too_large)?;
    }
    let mut at = encode_header(&laid).len() as u64;
    // The fixed variables first, then the record variables, each where the last one ends.
    for records in [false, true] {
        for (variable, &size) in laid.variables.iter_mut().zip(&slots) {
            let is_record = variable
                .dimensions
                .first()
                .is_some_and(|&dimension| header.dimensions[dimension].1 == 0);
            if is_record == records {
                variable.begin = at;
                at = at.checked_add(size as u64).ok_or_else(too_large)?;
            }
        }
    }
    if !laid.wide
        && laid
            .variables
            .iter()
            .any(|variable| variable.begin > u64::from(u32::MAX))
    {
        return Err(
            "the file is too large for the classic format; write it with \
                    format=\"NETCDF3_64BIT_OFFSET\""
                .to_owned(),
        );
    }
    Ok(laid)
}
