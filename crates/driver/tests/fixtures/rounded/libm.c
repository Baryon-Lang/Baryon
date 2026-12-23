/* The C library's mathematical functions, replaced by the runtime's correctly rounded ones.
 *
 * Built as a shared library and preloaded into Python, it makes NumPy, SciPy, AstroPy and ERFA
 * compute with the functions a Baryon program computes with, so that their results can be
 * recorded as references to match bit for bit (README.md beside this file). */

/* The function `name` of one number, for `double` and `float`. */
#define ONE(name)                                                                                  \
    double baryon_rt_##name##_f64(double);                                                         \
    float baryon_rt_##name##_f32(float);                                                           \
    double name(double x) { return baryon_rt_##name##_f64(x); }                                    \
    float name##f(float x) { return baryon_rt_##name##_f32(x); }

/* The function `name` of two numbers, for `double` and `float`. */
#define TWO(name)                                                                                  \
    double baryon_rt_##name##_f64(double, double);                                                 \
    float baryon_rt_##name##_f32(float, float);                                                    \
    double name(double x, double y) { return baryon_rt_##name##_f64(x, y); }                       \
    float name##f(float x, float y) { return baryon_rt_##name##_f32(x, y); }

ONE(sin)
ONE(cos)
ONE(tan)
ONE(asin)
ONE(acos)
ONE(atan)
ONE(sinh)
ONE(cosh)
ONE(tanh)
ONE(exp)
ONE(log)
ONE(log2)
ONE(log10)
ONE(cbrt)
TWO(atan2)
TWO(pow)
TWO(hypot)

/* C compilers join a sine and a cosine of one angle into these two. */
void sincos(double x, double *sine, double *cosine) {
    *sine = sin(x);
    *cosine = cos(x);
}

void sincosf(float x, float *sine, float *cosine) {
    *sine = sinf(x);
    *cosine = cosf(x);
}
