/* Windows (MinGW):  gcc contador.c -I..\include ..\target\release\spkui_fltk.dll -o contador.exe
   Linux:            gcc contador.c -I../include -L../target/release -lspkui_fltk -o contador */
#include <stdio.h>
#include "spkui_fltk.h"

static int64_t texto, boton;
static int clics = 0;

static void evento(int64_t id, const char *event, const char *value, void *user) {
    (void)value; (void)user;
    if (id == boton) {
        char s[64];
        snprintf(s, sizeof s, "Pulsado %d veces", ++clics);
        spkui_fltk_set(texto, "text", s);
        puts(s);
        fflush(stdout);
    }
}

int main(void) {
    texto = spkui_fltk_label(20, 20, 240, 24, "Sin pulsar");
    boton = spkui_fltk_button(20, 60, 120, 36, "Pulsar");
    spkui_fltk_set_event_callback(evento, NULL);
    return spkui_fltk_run("Contador (C)", 280, 130, NULL);
}
