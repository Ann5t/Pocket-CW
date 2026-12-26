// The UI thread owns Slint. No ArrayBuffer or JS string outlives its call.
#include <node_api.h>
#include <math.h>
#include <stdint.h>
#include <stdlib.h>

extern bool pcw_init(uint32_t, uint32_t, const char *, uint64_t);
extern int32_t pcw_event(int32_t, float, float, uint64_t);
extern int32_t pcw_key(const char *, uint64_t);
extern char *pcw_state(int32_t);
extern void pcw_release(char *);
extern bool pcw_draw(uint8_t *, size_t);

static napi_value error(napi_env env) {
    napi_throw_type_error(env, NULL, "Invalid calculator arguments");
    return NULL;
}

static bool read_string(napi_env env, napi_value value, char **dest) {
    size_t size = 0;
    if (napi_get_value_string_utf8(env, value, NULL, 0, &size) != napi_ok || size > 2000000)
        return false;
    char *str = malloc(size + 1);
    if (!str) return false;
    if (napi_get_value_string_utf8(env, value, str, size + 1, NULL) != napi_ok) {
        free(str);
        return false;
    }
    *dest = str;
    return true;
}

static bool get_numbers(napi_env env, napi_callback_info info, napi_value *args,
                        size_t count, size_t skip, double *values) {
    size_t n = count;
    if (napi_get_cb_info(env, info, &n, args, NULL, NULL) != napi_ok || n != count)
        return false;
    for (size_t i = 0; i < n; ++i) {
        if (i == skip) continue;
        if (napi_get_value_double(env, args[i], &values[i]) != napi_ok ||
            !isfinite(values[i]) || fabs(values[i]) > 9007199254740991.0)
            return false;
    }
    return true;
}

static bool size_ok(double w, double h) {
    return w >= 1 && h >= 1 && w * h <= 16000000;
}

static napi_value start(napi_env env, napi_callback_info info) {
    napi_value args[4], ret;
    double v[4];
    char *text;
    if (!get_numbers(env, info, args, 4, 2, v) || !size_ok(v[0], v[1]) ||
        v[3] < 0 || !read_string(env, args[2], &text)) return error(env);
    bool ok = pcw_init((uint32_t)v[0], (uint32_t)v[1], text, (uint64_t)v[3]);
    free(text);
    napi_get_boolean(env, ok, &ret);
    return ret;
}

static napi_value touch(napi_env env, napi_callback_info info) {
    napi_value args[4], ret;
    double v[4];
    if (!get_numbers(env, info, args, 4, 4, v) || v[0] < 0 || v[0] > 5 ||
        v[3] < 0 || ((int)v[0] == 5 && !size_ok(v[1], v[2]))) return error(env);
    int flags = pcw_event((int32_t)v[0], (float)v[1], (float)v[2], (uint64_t)v[3]);
    napi_create_int32(env, flags, &ret);
    return ret;
}

static napi_value input(napi_env env, napi_callback_info info) {
    napi_value args[2], ret;
    double v[2];
    char *text;
    if (!get_numbers(env, info, args, 2, 0, v) || v[1] < 0 ||
        !read_string(env, args[0], &text)) return error(env);
    int flags = pcw_key(text, (uint64_t)v[1]);
    free(text);
    napi_create_int32(env, flags, &ret);
    return ret;
}

static napi_value snapshot(napi_env env, napi_callback_info info) {
    napi_value args[1], ret;
    double v[1];
    if (!get_numbers(env, info, args, 1, 1, v) || (v[0] != 0 && v[0] != 1))
        return error(env);
    char *state = pcw_state((int32_t)v[0]);
    if (!state) return error(env);
    napi_status result = napi_create_string_utf8(env, state, NAPI_AUTO_LENGTH, &ret);
    pcw_release(state);
    return result == napi_ok ? ret : error(env);
}

static napi_value draw(napi_env env, napi_callback_info info) {
    napi_value args[1], ret;
    void *data;
    size_t size;
    double v[1];
    if (!get_numbers(env, info, args, 1, 0, v) ||
        napi_get_arraybuffer_info(env, args[0], &data, &size) != napi_ok) return error(env);
    napi_get_boolean(env, pcw_draw(data, size), &ret);
    return ret;
}

static napi_value init(napi_env env, napi_value exports) {
    napi_property_descriptor props[] = {
        {"start", NULL, start, NULL, NULL, NULL, napi_default, NULL},
        {"touch", NULL, touch, NULL, NULL, NULL, napi_default, NULL},
        {"input", NULL, input, NULL, NULL, NULL, napi_default, NULL},
        {"snapshot", NULL, snapshot, NULL, NULL, NULL, napi_default, NULL},
        {"draw", NULL, draw, NULL, NULL, NULL, napi_default, NULL}
    };
    napi_define_properties(env, exports, sizeof(props)/sizeof(props[0]), props);
    return exports;
}

#ifdef __OHOS__
static napi_module module = {
    .nm_version = 1,
    .nm_register_func = init,
    .nm_modname = "pocketcw"
};
__attribute__((constructor)) static void register_calculator(void) {
    napi_module_register(&module);
}
#else
NAPI_MODULE(pocketcw, init)
#endif
