import { TestBed } from '@angular/core/testing';
import { FileDialog } from '../../import/file-dialog';
import {
  CoverChangeRequest,
  CoverUpdateResult,
  ItemUpdateRequest,
  ItemUpdateResult,
  LibraryDetail,
  LibraryTransport,
  SetCoverRequest,
  descriptionLength,
} from '../../library/library-transport';
import { LIBRARIES } from '../../navigation/navigation';
import { NavigationService } from '../../navigation/navigation.service';
import { ItemDetailComponent } from './item-detail.component';

class FakeDialog extends FileDialog {
  image: string | null = 'C:\\portada.png';
  imageCalls = 0;

  openFiles(): Promise<string | string[] | null> {
    return Promise.resolve(null);
  }

  openFolder(): Promise<string | string[] | null> {
    return Promise.resolve(null);
  }

  openFile(): Promise<string | string[] | null> {
    return Promise.resolve(null);
  }

  openImage(): Promise<string | null> {
    this.imageCalls += 1;
    return Promise.resolve(this.image);
  }
}

class FakeLibrary extends LibraryTransport {
  updateCalls: ItemUpdateRequest[] = [];
  updateResult: ItemUpdateResult | null = null;
  pending: Promise<ItemUpdateResult> | null = null;
  coverCalls: SetCoverRequest[] = [];
  restoreCalls: CoverChangeRequest[] = [];
  coverResult: CoverUpdateResult | null = null;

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

  setCover(request: SetCoverRequest): Promise<CoverUpdateResult> {
    this.coverCalls.push({ ...request });
    return Promise.resolve(
      this.coverResult ?? {
        kind: 'saved',
        detail: detail({ cover: 'user/nueva.png', selectedCoverSource: 'user', hasEmbeddedCover: true }),
      },
    );
  }

  restoreCover(request: CoverChangeRequest): Promise<CoverUpdateResult> {
    this.restoreCalls.push({ ...request });
    return Promise.resolve(
      this.coverResult ?? {
        kind: 'saved',
        detail: detail({ cover: 'embedded/vieja.jpg', selectedCoverSource: 'embedded', hasEmbeddedCover: true }),
      },
    );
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
    selectedCoverSource: null,
    hasEmbeddedCover: false,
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
      description: request.description,
    },
  };
}

describe('ItemDetailComponent', () => {
  let library: FakeLibrary;
  let dialog: FakeDialog;

  beforeEach(async () => {
    library = new FakeLibrary();
    dialog = new FakeDialog();
    await TestBed.configureTestingModule({
      imports: [ItemDetailComponent],
      providers: [
        { provide: LibraryTransport, useValue: library },
        { provide: FileDialog, useValue: dialog },
      ],
    }).compileComponents();
  });

  async function openEditor(
    item = detail(),
    library = LIBRARIES[0],
  ): Promise<{ fixture: ReturnType<typeof TestBed.createComponent<ItemDetailComponent>>; element: HTMLElement }> {
    const fixture = TestBed.createComponent(ItemDetailComponent);
    fixture.componentRef.setInput('phase', 'ready');
    fixture.componentRef.setInput('item', item);
    fixture.componentRef.setInput('library', library);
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

  it('hides cover actions while editing and ignores a cancelled dialog', async () => {
    const fixture = TestBed.createComponent(ItemDetailComponent);
    fixture.componentRef.setInput('phase', 'ready');
    fixture.componentRef.setInput('item', detail({ hasEmbeddedCover: true, selectedCoverSource: 'embedded' }));
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    fixture.detectChanges();
    const element = fixture.nativeElement as HTMLElement;
    expect(button(element, 'Elegir portada')).toBeDefined();
    expect(element.textContent).not.toContain('Restaurar portada');

    dialog.image = null;
    button(element, 'Elegir portada').click();
    await fixture.whenStable();
    expect(library.coverCalls).toEqual([]);

    button(element, 'Editar').click();
    fixture.detectChanges();
    expect(element.textContent).not.toContain('Elegir portada');
    expect(element.textContent).not.toContain('Restaurar portada');
  });

  it('shows restore only for a different selected image and reports a cover conflict', async () => {
    const changes: LibraryDetail[] = [];
    const fixture = TestBed.createComponent(ItemDetailComponent);
    fixture.componentRef.setInput('phase', 'ready');
    fixture.componentRef.setInput(
      'item',
      detail({ cover: 'user/mia.png', selectedCoverSource: 'user', hasEmbeddedCover: true }),
    );
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    fixture.detectChanges();
    fixture.componentInstance.coverChanged.subscribe((item) => changes.push(item));
    const element = fixture.nativeElement as HTMLElement;
    expect(button(element, 'Restaurar portada')).toBeDefined();

    library.coverResult = {
      kind: 'conflict',
      detail: detail({ cover: 'user/ajena.png', selectedCoverSource: 'user', hasEmbeddedCover: true }),
    };
    button(element, 'Restaurar portada').click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(library.restoreCalls[0].baseCover).toBe('user/mia.png');
    expect(library.restoreCalls[0].baseCoverSource).toBe('user');
    expect(element.textContent).toContain('La portada de la ficha cambió. No se ha guardado la imagen.');
    expect(changes[0].cover).toBe('user/ajena.png');
    expect(element.textContent).toContain('Restaurar portada');
  });

  it('edits a video description and leaves the song without that field', async () => {
    const music = await openEditor();
    expect(music.element.querySelector('textarea')).toBeNull();
    expect(music.element.textContent).not.toContain('Restaurar descripción');

    const imported = 'Línea uno\nÑandú 🎵';
    const { fixture, element } = await openEditor(
      detail({
        description: 'Cambiada',
        imported: { title: 'Cancion', description: imported },
      }),
      LIBRARIES[1],
    );
    const area = element.querySelector('textarea') as HTMLTextAreaElement;
    expect(area.value).toBe('Cambiada');
    expect(descriptionLength('á🎵')).toBe(2);
    button(element, 'Restaurar descripción').click();
    fixture.detectChanges();
    expect(area.value).toBe(imported);

    area.value = '🎵'.repeat(4097);
    area.dispatchEvent(new Event('input'));
    fixture.detectChanges();
    button(element, 'Guardar').click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(library.updateCalls).toEqual([]);
    expect(element.textContent).toContain('La descripción es demasiado larga.');

    area.value = `  ${imported}  `;
    area.dispatchEvent(new Event('input'));
    fixture.detectChanges();
    button(element, 'Guardar').click();
    await fixture.whenStable();
    expect(library.updateCalls).toHaveLength(1);
    expect(library.updateCalls[0].library).toBe('video');
    expect(library.updateCalls[0].description).toBe(imported);
    expect(library.updateCalls[0].baseDescription).toBe('Cambiada');

    const movie = await openEditor(detail(), LIBRARIES[2]);
    expect(movie.element.querySelector('textarea')).not.toBeNull();
  });
});
