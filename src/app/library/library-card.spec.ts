import { coverUrl, displayTitle, formatDuration } from './library-card';

describe('library card text', () => {
  it('formats a known duration and leaves an unknown one out', () => {
    expect(formatDuration(null)).toBeNull();
    expect(formatDuration(52)).toBe('0:00');
    expect(formatDuration(1000)).toBe('0:01');
    expect(formatDuration(3_661_000)).toBe('1:01:01');
    expect(displayTitle('')).toBe('Sin título');
    expect(displayTitle('  ')).toBe('Sin título');
    expect(displayTitle('Cancion')).toBe('Cancion');
  });

  it('builds a cover url only for formats WebView2 can paint', () => {
    expect(coverUrl(null)).toBeNull();
    expect(coverUrl('embedded/11.jpg')).toBe('http://cover.localhost/embedded/11.jpg');
    expect(coverUrl('user/musica.png')).toBe('http://cover.localhost/user/musica.png');
    expect(coverUrl('embedded/nota.tiff')).toBeNull();
    expect(coverUrl('embedded/nota.webp')).toBeNull();
  });
});