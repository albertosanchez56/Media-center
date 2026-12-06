import { Injectable, computed, signal } from '@angular/core';
import { LIBRARIES, Library, Section } from './navigation';

@Injectable({ providedIn: 'root' })
export class NavigationService {
  private readonly current = signal<Section>('music');
  private leaveGuard: ((next: Section) => boolean) | null = null;

  readonly section = this.current.asReadonly();

  /** Biblioteca visible, o `null` si la zona central muestra otra sección. */
  readonly currentLibrary = computed<Library | null>(
    () => LIBRARIES.find((library) => library.id === this.current()) ?? null,
  );

  setLeaveGuard(guard: ((next: Section) => boolean) | null): void {
    this.leaveGuard = guard;
  }

  select(section: Section): void {
    if (section === this.current()) {
      return;
    }
    if (this.leaveGuard?.(section)) {
      return;
    }
    this.current.set(section);
  }
}
