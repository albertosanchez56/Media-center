import { LibraryId } from '../navigation/navigation';

export interface FolderStatus {
  path: string;
  state: 'proposed' | 'confirmed' | 'unavailable' | 'missing';
}

export interface ImportItem {
  source: string;
  state: string;
  message: string;
}

export interface ImportProgress {
  items: ImportItem[];
  finished: boolean;
}

export interface ImportRequest {
  library: LibraryId;
  mode: 'copy' | 'move';
  kind: 'files' | 'folder';
  paths: string[];
}

export interface AddCardRequest {
  library: LibraryId;
  path: string;
}

export interface AddCardReport {
  itemId: number;
  library: string;
  title: string;
  message: string;
}

export abstract class ImportTransport {
  abstract folderStatus(): Promise<FolderStatus>;
  abstract start(request: ImportRequest): Promise<void>;
  abstract cancel(): Promise<void>;
  abstract listen(handler: (progress: ImportProgress) => void): Promise<() => void>;
  abstract addCard(request: AddCardRequest): Promise<AddCardReport>;
}
