import { IconName } from '../shared/icon/icon.component';

export type LibraryId = 'music' | 'video' | 'movie';

export type Section = LibraryId | 'diagnostics';

export interface Library {
  id: LibraryId;
  name: string;
  icon: IconName;
  emptyTitle: string;
  emptyText: string;
}

export const LIBRARIES: readonly Library[] = [
  {
    id: 'music',
    name: 'Música',
    icon: 'music',
    emptyTitle: 'Todavía no hay música en tu biblioteca',
    emptyText: 'Importa canciones para verlas aquí.',
  },
  {
    id: 'video',
    name: 'Vídeos',
    icon: 'video',
    emptyTitle: 'Todavía no hay vídeos en tu biblioteca',
    emptyText: 'Importa vídeos para verlos aquí.',
  },
  {
    id: 'movie',
    name: 'Películas',
    icon: 'movie',
    emptyTitle: 'Todavía no hay películas en tu biblioteca',
    emptyText: 'Importa películas para verlas aquí.',
  },
];
