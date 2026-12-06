import { TestBed } from '@angular/core/testing';
import { ItemUpdateRequest, ItemUpdateResult, LibraryDetail, LibraryTransport } from '../../library/library-transport';
import { LIBRARIES } from '../../navigation/navigation';
import { NavigationService } from '../../navigation/navigation.service';
import { ItemDetailComponent } from './item-detail.component';

class FakeLibrary extends LibraryTransport {
  updateCalls: ItemUpdateRequest[] = [];
  updateResult: ItemUpdateResult | null = null;
  pending: Promise<ItemUpdateResult> | null = null;

  list(): Promise<never> {
    return Promise.reject('sin listado');
  }

  setFavorite(): Promise<boolean> {
    return Promise.resolve(true);
  }

  getItem(): Promise<LibraryDetail> {
    return Promise.reject('sin lectura');
  }

  updateItem(request: ItemUpdateRequest): Promise<ItemUpdateResult> {
    this.updateCalls.push({ ...request });
    return this.pending ?? Promise.resolve(this.updateResult ?? saved(request));
  }
}

function detail(partial: Partial<LibraryDetail> = {}): LibraryDetail {
  return {
    id: 2,
    title: 'Cancion',
    artist: 'Artista',
    album: 'Disco',
    genre: 'Rock',
    year: 1999,
    description: 'Notas',
    durationMs: 1000,
    favorite: false,
    cover: null,
    fileStatus: 'available',
    imported: { title: 'Cancion', artist: 'Artista', year: 1999 },
    ...partial,
  };
}

function saved(request: ItemUpdateRequest): ItemUpdateResult {
  return {
    kind: 'saved',
    detail: {
      ...detail(),
      title: request.title,
      artist: request.artist,
      album: request.album,
      genre: request.genre,
      year: request.year,
    },
  };
}

describe('ItemDetailComponent', () => {
  let library: FakeLibrary;

  beforeEach(async () => {
    library = new FakeLibrary();
    await TestBed.configureTestingModule({
      imports: [ItemDetailComponent],
      providers: [{ provide: LibraryTransport, useValue: library }],
    }).compileComponents();
  });

  async function openEditor(item = detail()): Promise<{ fixture: ReturnType<typeof TestBed.createComponent<ItemDetailComponent>>; element: HTMLElement }> {
    const fixture = TestBed.createComponent(ItemDetailComponent);
    fixture.componentRef.setInput('phase', 'ready');
    fixture.componentRef.setInput('item', item);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    fixture.componentRef.setInput('error', null);
    fixture.detectChanges();
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    element.querySelector<HTMLButtonElement>('.edit-card')!.click();
    fixture.detectChanges();
    return { fixture, element };
  }

  function field(element: HTMLElement, label: string): HTMLInputElement {
    const labels = [...element.querySelectorAll('label')];
    const match = labels.find((item) => item.textContent?.includes(label));
    return match!.querySelector('input') as HTMLInputElement;
  }

  function button(element: HTMLElement, text: string): HTMLButtonElement {
    return [...element.querySelectorAll('button')].find(
      (item) => item.textContent?.replace(/\s+/g, ' ').trim() === text,
    ) as HTMLButtonElement;
  }

  it('cancels without writing and restores only fields present in the snapshot', async () => {
    const { fixture, element } = await openEditor();
    expect(element.textContent).not.toContain('Restaurar género');
    expect(element.textContent).not.toContain('Restaurar álbum');
    expect(element.textContent).toContain('Restaurar título');

    field(element, 'Título').value = 'Otro';
    field(element, 'Título').dispatchEvent(new Event('input'));
    fixture.detectChanges();
    button(element, 'Restaurar título').click();
    fixture.detectChanges();
    expect(field(element, 'Título').value).toBe('Cancion');

    field(element, 'Artista').value = 'Nadie';
    field(element, 'Artista').dispatchEvent(new Event('input'));
    fixture.detectChanges();
    button(element, 'Cancelar').click();
    fixture.detectChanges();
    expect(library.updateCalls).toEqual([]);
    expect(element.querySelector('.edit-card')).not.toBeNull();
    expect(element.textContent).toContain('Artista');
  });

  it('keeps the typed text when the save conflicts and allows a favorite to save', async () => {
    const { fixture, element } = await openEditor();
    field(element, 'Título').value = 'Mia';
    field(element, 'Título').dispatchEvent(new Event('input'));
    fixture.detectChanges();
    library.updateResult = { kind: 'conflict', detail: detail({ title: 'Ajena', favorite: true }) };
    button(element, 'Guardar').click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(element.textContent).toContain('Los datos de la ficha cambiaron');
    expect(field(element, 'Título').value).toBe('Mia');
    expect(library.updateCalls[0].baseTitle).toBe('Cancion');

    library.updateResult = null;
    button(element, 'Guardar').click();
    await fixture.whenStable();
    expect(library.updateCalls[1].baseTitle).toBe('Ajena');
    expect(library.updateCalls[1].title).toBe('Mia');
    expect(library.updateCalls[1].baseYear).toBe(1999);
  });

  it('asks before leaving and does not start another save while one is pending', async () => {
    const { fixture, element } = await openEditor();
    const navigation = TestBed.inject(NavigationService);
    field(element, 'Año').value = '2001';
    field(element, 'Año').dispatchEvent(new Event('input'));
    fixture.detectChanges();
    expect(fixture.componentInstance.blockSection('video')).toBe(true);
    fixture.detectChanges();
    expect(navigation.section()).toBe('music');
    expect(element.textContent).toContain('Hay cambios sin guardar.');
    button(element, 'Seguir editando').click();
    fixture.detectChanges();
    expect(field(element, 'Año').value).toBe('2001');
    expect(element.textContent).not.toContain('Hay cambios sin guardar.');

    let release: (result: ItemUpdateResult) => void = () => undefined;
    library.pending = new Promise((resolve) => {
      release = resolve;
    });
    button(element, 'Guardar').click();
    fixture.detectChanges();
    expect(fixture.componentInstance.blockSection('video')).toBe(true);
    expect(element.textContent).not.toContain('Hay cambios sin guardar.');
    expect(library.updateCalls).toHaveLength(1);
    button(element, 'Guardando…').click();
    expect(library.updateCalls).toHaveLength(1);
    release(saved(library.updateCalls[0]));
    await fixture.whenStable();
    expect(navigation.section()).toBe('music');
  });
});
