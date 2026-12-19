<?php
/** spkui_fltk desde PHP (extensión FFI; en php.ini: extension=ffi). EXPERIMENTAL. */
class SpkuiFltk
{
    private FFI $lib;
    private array $handlers = [];
    private ?Closure $callback = null;

    public function __construct(?string $path = null)
    {
        $name = PHP_OS_FAMILY === 'Windows' ? 'spkui_fltk.dll' : (PHP_OS_FAMILY === 'Darwin' ? 'libspkui_fltk.dylib' : 'libspkui_fltk.so');
        $path ??= getenv('SPKUI_FLTK_DLL') ?: null;
        foreach ([$path, __DIR__ . "/$name", __DIR__ . "/../target/release/$name"] as $p) {
            if ($p && is_file($p)) { $path = $p; break; }
        }
        // la cabecera C, sin las líneas del preprocesador ni el bloque extern "C"
        $h = file_get_contents(__DIR__ . '/../include/spkui_fltk.h');
        $h = preg_replace(['/#ifdef __cplusplus.*?#endif/s', '/^\s*#.*$/m'], '', $h);
        $this->lib = FFI::cdef($h, $path ?? $name);
    }

    /** Todas las funciones de la cabecera: $ui->button(...), $ui->rect(...) sin el prefijo spkui_fltk_. */
    public function __call(string $name, array $args)
    {
        return $this->lib->{"spkui_fltk_$name"}(...$args);
    }

    public function get(int $id): string
    {
        $n = $this->lib->spkui_fltk_get($id, null, 0);
        $buf = $this->lib->new('char[' . ($n + 1) . ']');
        $this->lib->spkui_fltk_get($id, $buf, $n + 1);
        return FFI::string($buf);
    }

    /** La ruta elegida, o null si se cancela. filters: "Texto|txt,md|Todos|*" */
    public function open_file(string $title, string $filters = ''): ?string
    {
        $buf = $this->lib->new('char[4096]');
        return $this->lib->spkui_fltk_open_file($title, $filters, $buf, 4096) ? FFI::string($buf) : null;
    }

    public function save_file(string $title, string $filters = '', string $name = ''): ?string
    {
        $buf = $this->lib->new('char[4096]');
        return $this->lib->spkui_fltk_save_file($title, $filters, $name, $buf, 4096) ? FFI::string($buf) : null;
    }

    /** La función recibe el valor nuevo. El evento "load" va con id 0. */
    public function on(int $id, string $event, callable $f): void
    {
        $this->handlers["$id:$event"] = $f;
    }

    public function run(string $title, int $width, int $height, ?string $baseDir = null): int
    {
        $this->callback = function ($id, $event, $value, $user): void {
            if ($f = $this->handlers["$id:$event"] ?? null) {
                // una excepción no puede salir de un callback FFI
                try { $f($value); } catch (Throwable $e) { fwrite(STDERR, "$e\n"); }
            }
        };
        $this->lib->spkui_fltk_set_event_callback($this->callback, null);
        return $this->lib->spkui_fltk_run($title, $width, $height, $baseDir ?? getcwd());
    }
}
