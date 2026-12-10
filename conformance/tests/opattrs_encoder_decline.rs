// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-OPS-6.19-0050: an OpAttrs encoder declines; it never panics (KISS#433).

use kiss_conformance::opattrs::*;

fn refused<T: std::fmt::Debug + PartialEq>(got: Result<T, Decline>, field: &'static str) {
    assert_eq!(got, Err(Decline::Unencodable { field }), "KISS-OPS-6.19-0050: {field}");
}

#[test]
fn test_ops_opattrs_encoder_never_panics() {
    let fid = MathFidelityOrd::BitStable;
    let nine = [1u32; 9];
    let ok = [1u32; 2];
    // an operand rank with no reduce_axes word, at both edges and far past them
    for rank in [0, 9, usize::MAX] {
        refused(reduce_axes_reduction(&[0], rank), "rank");
        refused(reduce_axes_scan(0, rank), "rank");
        refused(encode_reduce_var(&[0], rank, true, true), "rank");
        refused(encode_reduction_family(&[0], rank, true), "rank");
        refused(encode_norm_axes(&[0], rank), "rank");
    }
    // an empty axis set, and an axis at or past the rank (64 would overflow a shift)
    for axes in [&[][..], &[2][..], &[64][..], &[usize::MAX][..]] {
        refused(reduce_axes_reduction(axes, 2), "reduce_axes");
        refused(encode_reduce(Monoid::Sum, axes, 2, true, 0, fid), "reduce_axes");
    }
    for axis in [2, 64, usize::MAX] {
        refused(encode_prefix_scan(Monoid::Sum, axis, 2, ScanExclusivity::Inclusive, 0, fid), "reduce_axes");
    }
    // an accumulator on a monoid that takes none
    refused(encode_reduce(Monoid::Max, &[0], 2, true, 3, fid), "accumulator");
    refused(encode_prefix_scan(Monoid::Min, 0, 2, ScanExclusivity::Inclusive, 3, fid), "accumulator");
    // a vector longer than MAX_RANK, in every position that carries one
    refused(window_param_vector(&nine), "window_vector_len");
    refused(encode_iota(3, &nine, 0), "window_vector_len");
    for bad in 0..5 {
        let v: Vec<&[u32]> = (0..5).map(|i| if i == bad { &nine[..] } else { &ok[..] }).collect();
        refused(encode_avg_pool(v[0], v[1], v[2], v[3], v[4], true), "window_vector_len");
        refused(encode_im2col(v[0], v[1], v[2], v[3], v[4], ColumnOrdering::ChannelMajor), "window_vector_len");
    }
    // the control: the widest legal request still encodes
    assert_eq!(reduce_axes_scan(7, 8), Ok(0xFFFE), "KISS-OPS-6.19-0050: rank 8 is legal");
}
