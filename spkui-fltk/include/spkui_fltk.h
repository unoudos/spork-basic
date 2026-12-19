/* spkui_fltk: ventana nativa con FLTK (sin WebView). EXPERIMENTAL.
 *
 * Crea los controles, pon la función de eventos y llama a spkui_fltk_run() desde el hilo principal.
 * Todo lo demás se puede llamar desde cualquier hilo, también desde dentro de un evento.
 * spkui_fltk is based in part on the work of the FLTK project (https://www.fltk.org).
 * Cadenas en UTF-8. Colores: "red", "#f00", "#ff0000", "rgb(...)", "rgba(...)".
 */
#ifndef SPKUI_FLTK_H
#define SPKUI_FLTK_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/* event: "load" (id 0), "click", "change" (value = nuevo valor), "close" (id de la ventana) o "timer" */
typedef void (*spkui_fltk_event_cb)(int64_t id, const char *event, const char *value, void *user);

const char *spkui_fltk_version(void);
/* frase que la licencia de FLTK pide mostrar, p. ej. en "Acerca de" */
const char *spkui_fltk_credits(void);

int64_t spkui_fltk_label(int x, int y, int w, int h, const char *text);
int64_t spkui_fltk_button(int x, int y, int w, int h, const char *text);
int64_t spkui_fltk_textbox(int x, int y, int w, int h);
int64_t spkui_fltk_textarea(int x, int y, int w, int h);
int64_t spkui_fltk_checkbox(int x, int y, int w, int h, const char *text);
int64_t spkui_fltk_combo(int x, int y, int w, int h, const char *options);   /* "a|b|c" */
int64_t spkui_fltk_slider(int x, int y, int w, int h, int min, int max, int value);

/* Más ventanas: devuelve su id y la deja como actual. Los controles, los dibujos y el ratón van a la
 * ventana actual (0 = la principal, la que abre run). En una ventana, set admite "visible" y "text" (título). */
int64_t spkui_fltk_window(const char *title, int width, int height);
void spkui_fltk_use_window(int64_t id);

/* prop: text, value, checked, enabled, visible, left, top, width, height, backcolor, forecolor, fontsize, align,
 * anchor ("left top right bottom": con dos bordes opuestos se estira, con right o bottom se mueve),
 * items (combo y lista) */
void spkui_fltk_set(int64_t id, const char *prop, const char *value);
int64_t spkui_fltk_listbox(int x, int y, int w, int h, const char *items);  /* "a|b|c" */

/* Diálogos: no vuelven hasta que se cierran. filters: "Texto|txt,md|Todos|*" ("" = sin filtro).
 * open_file/save_file copian la ruta en buf y devuelven su longitud (0 = cancelado). */
void spkui_fltk_message(const char *title, const char *text);
int  spkui_fltk_confirm(const char *title, const char *text);              /* 1 = sí */
int  spkui_fltk_open_file(const char *title, const char *filters, char *buf, int cap);
int  spkui_fltk_save_file(const char *title, const char *filters, const char *name, char *buf, int cap);

/* copia el valor en buf (hasta cap-1 bytes) y devuelve su longitud completa */
int  spkui_fltk_get(int64_t id, char *buf, int cap);
void spkui_fltk_theme(const char *name);                                     /* "light" | "dark" */

void spkui_fltk_set_event_callback(spkui_fltk_event_cb cb, void *user);
void spkui_fltk_timer(int64_t id, int ms);                                   /* ms = 0 lo quita */

/* dibujos: se ven al llamar a spkui_fltk_present(). En text, y es la línea base. */
void spkui_fltk_clear(const char *color);
void spkui_fltk_rect(int x, int y, int w, int h, const char *color);
void spkui_fltk_circle(int x, int y, int r, const char *color);
void spkui_fltk_line(int x, int y, int x2, int y2, const char *color);
void spkui_fltk_text(int x, int y, const char *text, int size, const char *color);
/* sw/sh <= 0: imagen entera; w/h <= 0: tamaño original. angle en grados; flip: 1 = x, 2 = y */
void spkui_fltk_image(const char *path, int sx, int sy, int sw, int sh, int x, int y, int w, int h, int angle, int flip);
void spkui_fltk_present(void);

int  spkui_fltk_key_down(const char *key);   /* "left", "space", "a", "shift", "mouse"... */
int  spkui_fltk_mouse_x(void);
int  spkui_fltk_mouse_y(void);

/* abre la ventana y no vuelve hasta que se cierra. 0 = bien, -1 = error. Solo una vez por proceso. */
int  spkui_fltk_run(const char *title, int width, int height, const char *base_dir);
void spkui_fltk_close(void);

#ifdef __cplusplus
}
#endif
#endif
