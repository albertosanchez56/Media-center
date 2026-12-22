import { TestBed } from '@angular/core/testing';
import { NavigationService } from '../../navigation/navigation.service';
import { playlistSection } from '../../navigation/navigation';
import { PlaylistCatalog } from '../../playlists/playlist-catalog';
import { Playlist, PlaylistTransport } from '../../playlists/playlist-transport';
import { PlaylistViewComponent } from './playlist-view.component';

class FakePlaylists extends PlaylistTransport {
  rows: Playlist[] = [{ id: 5, name: 'Viaje', library: 'movie' }];
  removed: number[] = [];

  list(): Promise<Playlist[]> {
    return Promise.resolve(this.rows);
  }

  create(): Promise<Playlist> {
    return Promise.reject('no');
  }

  rename(request: { id: number; name: string }): Promise<Playlist> {
    const renamed = { id: request.id, name: request.name.trim(), library: 'movie' as const };
    this.rows = [renamed];
    return Promise.resolve(renamed);
  }

  remove(id: number): Promise<void> {
    this.removed.push(id);
    this.rows = [];
    return Promise.resolve();
  }
}

describe('PlaylistViewComponent', () => {
  let transport: FakePlaylists;

  beforeEach(async () => {
    transport = new FakePlaylists();
    await TestBed.configureTestingModule({
      imports: [PlaylistViewComponent],
      providers: [{ provide: PlaylistTransport, useValue: transport }],
    }).compileComponents();
    const catalog = TestBed.inject(PlaylistCatalog);
    catalog.load();
    await Promise.resolve();
  });

  it('renames the open playlist and updates the title', async () => {
    const fixture = TestBed.createComponent(PlaylistViewComponent);
    fixture.componentRef.setInput('playlistId', 5);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Renombrar')!.click();
    fixture.detectChanges();
    const input = element.querySelector('input') as HTMLInputElement;
    input.value = 'Estrenos';
    input.dispatchEvent(new Event('input'));
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Guardar nombre')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(element.querySelector('h1')?.textContent).toBe('Estrenos');
  });

  it('asks with the name and the library, and cancel does not delete', async () => {
    const fixture = TestBed.createComponent(PlaylistViewComponent);
    fixture.componentRef.setInput('playlistId', 5);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Eliminar')!.click();
    fixture.detectChanges();
    expect(element.textContent).toContain('Viaje');
    expect(element.textContent).toContain('Películas');
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Cancelar')!.click();
    fixture.detectChanges();
    expect(transport.removed).toEqual([]);
  });

  it('returns to the last library after deleting the open playlist', async () => {
    const navigation = TestBed.inject(NavigationService);
    navigation.select('movie');
    navigation.select(playlistSection(5));
    const fixture = TestBed.createComponent(PlaylistViewComponent);
    fixture.componentRef.setInput('playlistId', 5);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Eliminar')!.click();
    fixture.detectChanges();
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.trim() === 'Eliminar playlist')!
      .click();
    await fixture.whenStable();
    expect(transport.removed).toEqual([5]);
    expect(navigation.section()).toBe('movie');
  });
});
