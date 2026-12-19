// Cheerio (jQuery para analizar HTML) cargado como módulo ES desde jsdelivr.
// Uso desde Spork:  import "js=cheerio-util.js"
var __cheerio = null;

async function cheerio_cargar() {
  if (!__cheerio) __cheerio = await import("https://cdn.jsdelivr.net/npm/cheerio@1.0.0/+esm");
  return true;
}

// Texto de cada elemento que cumple el selector CSS
function cheerio_textos(html, selector) {
  const $ = __cheerio.load(html);
  return $(selector).map((i, el) => $(el).text().trim()).get();
}

// Valor de un atributo (href, src…) de cada elemento que cumple el selector
function cheerio_attrs(html, selector, attr) {
  const $ = __cheerio.load(html);
  return $(selector).map((i, el) => $(el).attr(attr)).get();
}

// Descarga una página por el proxy de vspk (sin problemas de CORS)
async function descargar(url) {
  const r = await fetch("/proxy?url=" + encodeURIComponent(url));
  return await r.text();
}
