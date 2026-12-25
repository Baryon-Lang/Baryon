//! What to write instead of a name of `Photutils`' that `photutils` does not take (roadmap 4.7.70).
//!
//! `Photutils` 3 renamed many members, columns and parameters, and still takes the old names with a
//! warning, so most programs and tutorials have those. `Photutils-Baryon` has the new ones, those of
//! 3.2.0 for isophotes and sky errors too (roadmap 1.14.56, 1.14.62). A note names another spelling
//! only where the class, the table or the call at hand has it, so no list of classes is kept here.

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
        "sky_centroid_ra_err" => &["sky_centroid_lon_err"],
        "sky_centroid_dec_err" => &["sky_centroid_lat_err"],
        "sky_centroid_win_ra_err" => &["sky_centroid_win_lon_err"],
        "sky_centroid_win_dec_err" => &["sky_centroid_win_lat_err"],
        "sky_centroid_quad_ra_err" => &["sky_centroid_quad_lon_err"],
        "sky_centroid_quad_dec_err" => &["sky_centroid_quad_lat_err"],
        "seed" => &["rng"],
        _ => isophote_names(wanted),
    }
}

/// [`other_names`] of the isophote classes, their tables and the settings of their fit.
fn isophote_names(wanted: &str) -> &'static [&'static str] {
    match wanted {
        "intens" | "mean" => &["intensity"],
        "int_err" | "intens_err" => &["intensity_err"],
        "eps" => &["ellipticity"],
        "ellip_err" => &["ellipticity_err"],
        "pa" | "position_angle" => &["orientation"],
        "pa_err" => &["orientation_err"],
        "x0" => &["x_center"],
        "y0" => &["y_center"],
        "x0_err" => &["x_center_err"],
        "y0_err" => &["y_center_err"],
        "grad" => &["gradient"],
        "grad_error" | "gradient_error" => &["gradient_err"],
        "grad_r_error" | "grad_rerror" | "gradient_relative_error" => &["gradient_rel_err"],
        "pix_stddev" => &["pixel_stddev"],
        "sarea" => &["sector_area"],
        "ndata" => &["n_data"],
        "nflag" | "n_flag" => &["n_discarded"],
        "niter" => &["n_iter"],
        "tflux_e" => &["total_flux_ellipse"],
        "tflux_c" => &["total_flux_circle"],
        "npix_e" => &["n_pixels_ellipse"],
        "npix_c" => &["n_pixels_circle"],
        "actual_points" => &["n_valid"],
        "total_points" => &["n_total"],
        "astep" => &["step"],
        "integrmode" => &["integration_mode"],
        "sma0" => &["sma_start"],
        "minsma" => &["min_sma"],
        "maxsma" => &["max_sma"],
        "conver" => &["convergence"],
        "minit" => &["miniters"],
        "maxit" => &["maxiters"],
        "fflag" => &["min_valid_fraction"],
        "maxgerr" => &["max_gradient_rel_err"],
        "linear" => &["linear_growth"],
        "maxrit" => &["max_iterative_sma"],
        "fix_pa" => &["fix_orientation"],
        "fix_eps" => &["fix_ellipticity"],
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

/// [`renamed_note`] for a member or a parameter. Photutils' older name of an isophote's angle is a
/// number of radians, so it says that the new one has a unit.
pub(crate) fn renamed_value_note(wanted: &str, has: impl Fn(&str) -> bool) -> Option<String> {
    let note = renamed_note(wanted, has)?;
    Some(match wanted {
        "pa" | "pa_err" | "position_angle" => {
            format!("{note}; it is an angle with a unit, and `{wanted}` a number of radians")
        }
        _ => note,
    })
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
    // What 0.5.0 called an argument that `Photutils` has always had under one name (1.14.58).
    let own = match wanted {
        "params" => "params_table",
        "isophotes" => "iso_list",
        "stars" => "stars_list",
        _ => "",
    };
    if !own.is_empty() && has(own) {
        return Some(format!("write `{own}`, its name in Photutils"));
    }
    renamed_value_note(wanted, has).or_else(|| {
        let note = match wanted {
            "maxgerr" | "going_inwards" => "leave it out: Photutils takes it and does not use it",
            "progress_bar" => "leave it out: no progress is shown",
            "nproc" | "n_processes" | "n_jobs" | "n_threads" => "leave it out: every core is used",
            _ => return None,
        };
        Some(note.to_owned())
    })
}
