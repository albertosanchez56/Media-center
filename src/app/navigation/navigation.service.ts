import { Injectable, computed, signal } from '@angular/core';
import { LIBRARIES, Library, LibraryId, Section, sameSection } from './navigation';

@Injectable({ providedIn: 'root' })
export class NavigationService {
  private readonly current = signal<Section>('music');
  private lastLibrary: LibraryId = 'music';
  private leaveGuard: ((next: Section) => boolean) | null = null;

  readonly section = this.current.asReadonly();

  /** Biblioteca visible, o `null` si la zona central muestra otra sección. */
  readonly currentLibrary = computed<Library | null>(
    () => LIBRARIES.find((library) => library.id === this.current()) ?? null,
  );

  readonly currentPlaylistId = computed<number | null>(() => {
    const section = this.current();
    return typeof section === 'object' ? section.id : null;
  });

  setLeaveGuard(guard: ((next: Section) => boolean) | null): void {
    this.leaveGuard = guard;
  }

  select(section: Section): void {
    if (sameSection(section, this.current())) {
      return;
    }
    if (this.leaveGuard?.(section)) {
      return;
    }
    if (section === 'music' || section === 'video' || section === 'movie') {
      this.lastLibrary = section;
    }
    this.current.set(section);
  }

  /** Vuelve a la última biblioteca válida. No pasa por el guardián: la playlist ya no está. */
  returnToLibrary(): void {
    this.current.set(this.lastLibrary);
  }
}
