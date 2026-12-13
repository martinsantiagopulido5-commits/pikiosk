# ParlanteOS — integración de la UI

## Estado del alcance
Este repositorio contiene la UI Rust derivada de PiKiosk. La UI no debe presentar
como funcional una fuente o dispositivo hasta que su backend esté implementado y
probado en la Raspberry Pi 3B+ con Raspberry Pi OS Lite 64-bit.

### Navegación y pantalla
- Reloj de 12 horas con AM/PM.
- Página principal Audio: Local (USB/DVD) y Streaming (YouTube/Spotify).
- Página principal Coding: acceso a Thonny y diagnóstico GPIO con libgpiod.
- Configuración Bluetooth: estado del servicio BlueZ/controlador y controles para
  activar/desactivar el servicio. No se muestra una lista de dispositivos.
- Secciones originales Home, Apps y Settings se conservan.

### Límites actuales que deben quedar visibles
- USB/DVD abre el directorio /media en el gestor de archivos; todavía no es un
  reproductor integrado ni detecta/selecciona automáticamente una unidad.
- YouTube y Spotify abren sus sitios en el navegador; no hay reproductor integrado.
- Los controles BlueZ requieren permisos sudoers limitados para systemctl.
  A2DP depende de BlueZ y PipeWire configurados en el sistema.
- Coding permite consultar gpioinfo desde la UI y abre Thonny solo si hay una
  sesión gráfica. La configuración de pines desde la UI sigue pendiente.
- No se debe trasladar el control de motores, ventiladores o ARGB al Raspberry Pi.
  Esas funciones siguen perteneciendo al Arduino Mega.
- No incluir ESP32 en la arquitectura ParlanteOS.

### Arranque y recuperación
- Se incluye una unidad systemd de ejemplo con reinicio automático si kiosk-ui
  termina o falla.
- El instalador copia binario y unidad y recarga systemd, pero NO habilita ni
  inicia el servicio. La activación en el dispositivo requiere decisión manual.
- Se incluye un tema Plymouth textual para la identidad ParlanteOS / AURION;
  requiere instalar Plymouth y seleccionarlo manualmente.

### Funciones excluidas explícitamente
- Dispositivos BT / listado de dispositivos emparejados.
- Controles LED.
- Pi-Apps.

## Validación

El workflow valida la estructura, ejecuta cargo check y cargo test, compila un binario
aarch64-unknown-linux-gnu para Raspberry Pi y adjunta logs/diagnósticos incluso si falla. Una validación Rust correcta
no certifica por sí sola la reproducción multimedia, Bluetooth, GPIO, pantalla,
arranque o hardware. Esas funciones requieren pruebas físicas en la Raspberry Pi.