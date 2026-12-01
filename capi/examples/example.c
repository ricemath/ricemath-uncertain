#include "ricemath_uncertain.h"
#include <stdio.h>

static int print_result(const char *name, const rm_uncertain *value)
{
    double nominal;
    double deviation;
    if (rm_uncertain_nominal(value, &nominal) != RM_UNCERTAIN_OK) {
        return 0;
    }
    if (rm_uncertain_std_dev(value, &deviation) != RM_UNCERTAIN_OK) {
        return 0;
    }
    printf("%s: %.15g %.15g\n", name, nominal, deviation);
    return 1;
}

static int calculate(rm_uncertain **xy, rm_uncertain **r)
{
    const double nominals[] = {3.0, 2.0};
    const double matrix[] = {0.16, 0.06, 0.06, 0.09};
    if (rm_uncertain_correlated_values(nominals, matrix, 2, xy) != RM_UNCERTAIN_OK) {
        return 1;
    }
    if (rm_uncertain_mul(xy[0], xy[1], &r[0]) != RM_UNCERTAIN_OK) {
        return 1;
    }
    if (rm_uncertain_div(xy[0], xy[1], &r[1]) != RM_UNCERTAIN_OK) {
        return 1;
    }
    if (rm_uncertain_sub(xy[0], xy[0], &r[2]) != RM_UNCERTAIN_OK) {
        return 1;
    }
    if (rm_uncertain_sin(xy[0], &r[3]) != RM_UNCERTAIN_OK) {
        return 1;
    }
    return 0;
}

static int print_results(rm_uncertain *const *r)
{
    const char *names[] = {"x * y", "x / y", "x - x", "sin(x)"};
    double correlation;
    for (size_t i = 0; i < 4; ++i) {
        if (!print_result(names[i], r[i])) {
            return 1;
        }
    }
    if (rm_uncertain_correlation(r[0], r[1], &correlation) != RM_UNCERTAIN_OK) {
        return 1;
    }
    printf("correlation: %.15g\n", correlation);
    return 0;
}

int main(void)
{
    rm_uncertain *xy[2] = {NULL, NULL};
    rm_uncertain *r[4] = {NULL, NULL, NULL, NULL};
    rm_uncertain *h = NULL;
    int32_t status;
    int result = 1;
    if (calculate(xy, r) != 0) {
        goto cleanup;
    }
    if (print_results(r) != 0) {
        goto cleanup;
    }
    status = rm_uncertain_new(1.0, -1.0, &h);
    printf("status: %d %s\n", (int)status, rm_uncertain_status_name(status));
    result = 0;
cleanup:
    for (size_t i = 0; i < 4; ++i) {
        rm_uncertain_free(r[i]);
    }
    for (size_t i = 0; i < 2; ++i) {
        rm_uncertain_free(xy[i]);
    }
    rm_uncertain_free(h);
    return result;
}
