<?php

declare(strict_types=1);

namespace Spkui;

use Closure;
use FFI;
use RuntimeException;
use Throwable;

/** Controles nativos de spkui (FLTK), sin WebView. Necesita extension=ffi y la librería spkui_native. EXPERIMENTAL. */
final class Native
{
    private FFI $lib;
    private array $handlers = [];
    private ?Closure $callback = null;

    public function __construct(?string $path = null)
    {
        // SPKUI_NATIVE_DLL o target/release
        $name = ['Windows' => 'spkui_native.dll', 'Darwin' => 'libspkui_native.dylib'][PHP_OS_FAMILY] ?? 'libspkui_native.so';
        $path ??= getenv('SPKUI_NATIVE_DLL') ?: __DIR__ . '/../target/release/' . $name;
        // la cabecera C, sin las líneas del preprocesador ni el bloque extern "C"
        $h = file_get_contents(__DIR__ . '/../c/spkui_native.h');
        $h = preg_replace(['/#ifdef __cplusplus.*?#endif/s', '/^\s*#.*$/m'], '', $h);
        try {
            $this->lib = FFI::cdef($h, $path);
        } catch (FFI\Exception $e) {
            throw new RuntimeException("$path no incluye los controles nativos; compila con cargo build --release", 0, $e);
        }
    }

    /** Todas las funciones de la cabecera: $ui->button(...), $ui->rect(...) sin el prefijo spkui_native_. */
    public function __call(string $name, array $args)
    {
        return $this->lib->{"spkui_native_$name"}(...$args);
    }

    public function get(int $id): string
    {
        $n = $this->lib->spkui_native_get($id, null, 0);
        $buf = $this->lib->new('char[' . ($n + 1) . ']');
        $this->lib->spkui_native_get($id, $buf, $n + 1);
        return FFI::string($buf);
    }

    /** La ruta elegida, o null si se cancela. filters: "Texto|txt,md|Todos|*" */
    public function open_file(string $title, string $filters = ''): ?string
    {
        $buf = $this->lib->new('char[4096]');
        return $this->lib->spkui_native_open_file($title, $filters, $buf, 4096) ? FFI::string($buf) : null;
    }

    public function save_file(string $title, string $filters = '', string $name = ''): ?string
    {
        $buf = $this->lib->new('char[4096]');
        return $this->lib->spkui_native_save_file($title, $filters, $name, $buf, 4096) ? FFI::string($buf) : null;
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
        $this->lib->spkui_native_set_event_callback($this->callback, null);
        return $this->lib->spkui_native_run($title, $width, $height, $baseDir ?? getcwd());
    }
}
