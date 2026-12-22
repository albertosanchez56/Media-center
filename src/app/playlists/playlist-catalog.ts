import { Injectable, inject, signal } from '@angular/core';
import { LibraryId } from '../navigation/navigation';
import { describeError } from '../shared/describe-error';
import { Playlist, PlaylistTransport } from './playlist-transport';

@Injectable({ providedIn: 'root' })
export class PlaylistCatalog {
  private readonly transport = inject(PlaylistTransport);
  private generation = 0;

  readonly playlists = signal<Playlist[]>([]);
  readonly error = signal<string | null>(null);
  readonly busy = signal(false);

  load(): void {
    const generation = ++this.generation;
    void this.transport.list().then(
      (rows) => {
        if (generation !== this.generation) {
          return;
        }
        this.playlists.set(sortPlaylists(rows));
        this.error.set(null);
      },
      (failure: unknown) => {
        if (generation !== this.generation) {
          return;
        }
        this.error.set(describeError(failure));
      },
    );
  }

  byId(id: number): Playlist | undefined {
    return this.playlists().find((playlist) => playlist.id === id);
  }

  async create(name: string, library: LibraryId): Promise<Playlist | null> {
    this.busy.set(true);
    this.error.set(null);
    try {
      const created = await this.transport.create({ name, library });
      this.generation += 1;
      this.playlists.update((rows) => sortPlaylists([...rows.filter((row) => row.id !== created.id), created]));
      return created;
    } catch (failure) {
      this.error.set(describeError(failure));
      return null;
    } finally {
      this.busy.set(false);
    }
  }

  async rename(id: number, name: string): Promise<Playlist | null> {
    this.busy.set(true);
    this.error.set(null);
    try {
      const renamed = await this.transport.rename({ id, name });
      this.generation += 1;
      this.playlists.update((rows) =>
        sortPlaylists(rows.map((row) => (row.id === renamed.id ? renamed : row))),
      );
      return renamed;
    } catch (failure) {
      this.error.set(describeError(failure));
      return null;
    } finally {
      this.busy.set(false);
    }
  }

  async remove(id: number): Promise<boolean> {
    this.busy.set(true);
    this.error.set(null);
    try {
      await this.transport.remove(id);
      this.generation += 1;
      this.playlists.update((rows) => rows.filter((row) => row.id !== id));
      return true;
    } catch (failure) {
      this.error.set(describeError(failure));
      return false;
    } finally {
      this.busy.set(false);
    }
  }
}

function sortPlaylists(rows: Playlist[]): Playlist[] {
  return [...rows].sort((left, right) => {
    const order = foldAscii(left.name).localeCompare(foldAscii(right.name));
    return order !== 0 ? order : left.id - right.id;
  });
}

/** `COLLATE NOCASE` solo pliega el ASCII. */
function foldAscii(value: string): string {
  return value.replace(/[A-Z]/g, (letter) => letter.toLowerCase());
}
