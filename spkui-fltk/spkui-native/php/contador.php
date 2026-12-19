<?php
require __DIR__ . '/Native.php';
use Spkui\Native;

$ui = new Native();
$texto = $ui->label(20, 20, 240, 24, 'Sin pulsar');
$boton = $ui->button(20, 60, 120, 36, 'Pulsar');
$clics = 0;

$ui->on($boton, 'click', function () use ($ui, $texto, &$clics) {
    $clics++;
    $ui->set($texto, 'text', "Pulsado $clics veces");
    echo "Pulsado $clics veces\n";
});

$ui->run('Contador (PHP)', 280, 130);
