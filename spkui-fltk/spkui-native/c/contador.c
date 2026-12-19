/* Windows (MinGW):  gcc contador.c ..\target\release\spkui_native.dll -o contador.exe
   Linux:            gcc contador.c -L../target/release -lspkui_native -o contador */
#include <stdio.h>
#include "spkui_native.h"

static int64_t texto, boton;
static int clics = 0;

static void evento(int64_t id, const char *event, const char *value, void *user) {
    (void)value; (void)user;
    if (id == boton) {
        char s[64];
        snprintf(s, sizeof s, "Pulsado %d veces", ++clics);
        spkui_native_set(texto, "text", s);
        puts(s);
        fflush(stdout);
    }
}

int main(void) {
    texto = spkui_native_label(20, 20, 240, 24, "Sin pulsar");
    boton = spkui_native_button(20, 60, 120, 36, "Pulsar");
    spkui_native_set_event_callback(evento, NULL);
    return spkui_native_run("Contador (C)", 280, 130, NULL);
}
