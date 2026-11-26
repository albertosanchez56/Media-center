const DISPLAYABLE_COVERS = new Set(['jpg', 'jpeg', 'png', 'gif', 'bmp']);

export function displayTitle(title: string): string {
  return title.trim().length === 0 ? 'Sin título' : title;
}

/** `durationMs` nulo no se convierte en una duración. Menos de un segundo sí es `0:00`. */
export function formatDuration(durationMs: number | null): string | null {
  if (durationMs === null || !Number.isFinite(durationMs) || durationMs < 0) {
    return null;
  }
  const total = Math.floor(durationMs / 1000);
  const seconds = total % 60;
  const minutes = Math.floor(total / 60) % 60;
  const hours = Math.floor(total / 3600);
  const padded = seconds.toString().padStart(2, '0');
  if (hours > 0) {
    return `${hours}:${minutes.toString().padStart(2, '0')}:${padded}`;
  }
  return `${minutes}:${padded}`;
}

/**
 * WebView2 muestra JPEG, PNG, GIF y BMP. TIFF se guarda, pero el motor no lo pinta:
 * en ese caso no se pide la imagen y la ficha usa el icono.
 */
export function coverUrl(cover: string | null): string | null {
  if (cover === null || cover.length === 0) {
    return null;
  }
  const name = cover.slice(cover.lastIndexOf('/') + 1);
  const dot = name.lastIndexOf('.');
  const extension = dot === -1 ? '' : name.slice(dot + 1).toLowerCase();
  if (!DISPLAYABLE_COVERS.has(extension)) {
    return null;
  }
  const encoded = cover.split('/').map((part) => encodeURIComponent(part)).join('/');
  return `http://cover.localhost/${encoded}`;
}
