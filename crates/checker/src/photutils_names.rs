//! What to write instead of a name of `Photutils`' that `photutils` does not take (roadmap 4.7.70).
//!
//! `Photutils` 3 renamed many members, columns and parameters, and still takes the old names with a
//! warning, so most programs and tutorials have those. `Photutils-Baryon` has the new ones, but for
//! isophotes, which keep the names of 3.1.1. A note names another spelling only where the class,
//! the table or the call at hand has it, so no list of classes is kept here.

/// Names that a name of `Photutils`' may have in Baryon, the likeliest first.
fn other_names(wanted: &str) -> &'static [&'static str] {
    match wanted {
        "xcentroid" => &["x_centroid"],
        "ycentroid" => &["y_centroid"],
        "xcentroid_win" => &["x_centroid_win"],
        "ycentroid_win" => &["y_centroid_win"],
        "xcentroid_quad" => &["x_centroid_quad"],
        "ycentroid_quad" => &["y_centroid_quad"],
        "xcenter" => &["x_center"],
        "ycenter" => &["y_center"],
        "npix" | "npixels" => &["n_pixels"],
        "nlevels" => &["n_levels"],
        "nlabels" => &["n_labels"],
        "nsigma" => &["n_sigma"],
        "napers" => &["n_apertures"],
        "napers_used" => &["n_apertures_used"],
        "niters" => &["n_iters"],
        "nclip" => &["n_clip"],
        "npeaks" => &["n_peaks"],
        "brightest" => &["n_brightest"],
        "peakmax" => &["peak_max"],
        "border_width" => &["border"],
        "localbkg_width" => &["local_bkg_width"],
        "localbkg_estimator" => &["local_bkg_estimator"],
        "include_localbkg" => &["include_local_bkg"],
        "bkgrms_estimator" => &["bkg_rms_estimator"],
        "apermask_method" => &["aperture_mask_method"],
        "detection_cat" => &["detection_catalog"],
        "segment_img" => &["segmentation_image"],
        "semimajor_sigma" => &["semimajor_axis"],
        "semiminor_sigma" => &["semiminor_axis"],
        "fluxfrac_radius" => &["flux_radius"],
        "kron_fluxerr" => &["kron_flux_err"],
        "segment_fluxerr" => &["segment_flux_err"],
        "covar_sigx2" => &["covariance_xx"],
        "covar_sigy2" => &["covariance_yy"],
        "covar_sigxy" => &["covariance_xy"],
        "cxx" => &["ellipse_cxx"],
        "cxy" => &["ellipse_cxy"],
        "cyy" => &["ellipse_cyy"],
        "maxval_index" => &["max_value_index"],
        "minval_index" => &["min_value_index"],
        "maxval_xindex" => &["max_value_xindex"],
        "maxval_yindex" => &["max_value_yindex"],
        "minval_xindex" => &["min_value_xindex"],
        "minval_yindex" => &["min_value_yindex"],
        "data" => &["data_cutout"],
        "error" => &["error_cutout"],
        "convdata" => &["conv_data_cutout"],
        "background" => &["background_cutout"],
        "segment" => &["segment_cutout"],
        "data_sumcutout" => &["data_sum_cutout"],
        "error_sumcutout" => &["error_sum_cutout"],
        "get_id" => &["select_id"],
        "get_ids" => &["select_ids"],
        "get_label" => &["select_label"],
        "get_labels" => &["select_labels"],
        "pa" => &["orientation"],
        "intensity" => &["intens"],
        "intensity_err" => &["int_err", "intens_err"],
        "ellipticity" => &["eps"],
        "ellipticity_err" => &["ellip_err"],
        "x_center" => &["x0"],
        "y_center" => &["y0"],
        _ => &[],
    }
}

/// The note for `wanted`, a member, a column or a parameter that is missing, when it has another
/// name here. `has` says whether there is one of a name.
pub(crate) fn renamed_note(wanted: &str, has: impl Fn(&str) -> bool) -> Option<String> {
    let name = other_names(wanted).iter().find(|name| has(name))?;
    Some(format!(
        "write `{name}`: Photutils has both names, and Baryon one"
    ))
}

/// The note for a class of `photutils` that has no field or method `wanted`, when `Photutils`' has
/// one that works another way here.
pub(crate) fn member_note(wanted: &str) -> Option<&'static str> {
    Some(match wanted {
        "do_photometry" => {
            "write `aperture_photometry(data, aperture)`, whose column `aperture_sum` has the \
             fluxes: `from photutils.aperture import aperture_photometry`"
        }
        _ => return None,
    })
}

/// The note for `<module>.<member>`, a class that `photutils` had in 0.5.0 and has another way now.
pub(crate) fn module_note(module: &str, member: &str) -> Option<&'static str> {
    (module, member)
        .eq(&("photutils.aperture", "PhotometryTable"))
        .then_some(
            "`aperture_photometry` gives a data frame: `DataFrame[ApertureRow]`, or \
             `DataFrame[SkyApertureRow]` with `wcs=`",
        )
}

/// The note for a function or class of `photutils` that has no parameter `wanted`, when
/// `Photutils`' has one. `has` says whether it has a parameter of a name.
pub(crate) fn parameter_note(wanted: &str, has: impl Fn(&str) -> bool) -> Option<String> {
    renamed_note(wanted, has).or_else(|| {
        let note = match wanted {
            "progress_bar" => "leave it out: no progress is shown",
            "nproc" | "n_processes" | "n_jobs" | "n_threads" => "leave it out: every core is used",
            _ => return None,
        };
        Some(note.to_owned())
    })
}
