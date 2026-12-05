use crate::PhaseSpan;

pub(crate) fn ease_in_out_cubic(progress: f64) -> f64 {
    if progress < 0.5 { 4.0 * progress.powi(3) } else { 1.0 - (-2.0 * progress + 2.0).powi(3) / 2.0 }
}

pub(crate) fn ease_in_out_cubic_rate_of(progress: f64) -> f64 {
    if progress < 0.5 { 12.0 * progress * progress } else { 12.0 * (1.0 - progress) * (1.0 - progress) }
}

pub(crate) fn ease_in_to_glide(progress: f64) -> f64 {
    progress * progress * (2.75 - 1.75 * progress)
}

pub(crate) fn glide_rate_of(progress: f64) -> f64 {
    progress * (5.5 - 5.25 * progress)
}

pub(crate) fn progress_between(start_seconds: f64, end_seconds: f64, seconds: f64) -> f64 {
    if end_seconds <= start_seconds {
        return if seconds >= end_seconds { 1.0 } else { 0.0 };
    }

    ((seconds - start_seconds) / (end_seconds - start_seconds)).clamp(0.0, 1.0)
}

pub(crate) fn smooth_progress_between(start_seconds: f64, end_seconds: f64, seconds: f64) -> f64 {
    let progress = progress_between(start_seconds, end_seconds, seconds);

    progress * progress * (3.0 - 2.0 * progress)
}

pub(crate) fn smooth_progress_integral_between(start_seconds: f64, end_seconds: f64, seconds: f64) -> f64 {
    if end_seconds <= start_seconds {
        return (seconds - end_seconds).max(0.0);
    }

    let progress = progress_between(start_seconds, end_seconds, seconds);

    (end_seconds - start_seconds) * (progress.powi(3) - progress.powi(4) / 2.0) + (seconds - end_seconds).max(0.0)
}

pub(crate) fn progress_within(span: PhaseSpan, seconds: f64) -> f64 {
    progress_between(span.start, span.end, seconds)
}
