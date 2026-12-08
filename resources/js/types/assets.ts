export interface AssetCategory {
    id: number;
    name: string;
    description: string | null;
    is_active: boolean;
}

export interface Location {
    id: number;
    name: string;
    description: string | null;
    is_active: boolean;
    parent_id: number | null;
    parent?: { id: number; name: string } | null;
}

export interface LocationOption {
    id: number;
    label: string;
    is_active: boolean;
}

export interface Paginated<T> {
    data: T[];
    total: number;
    links: { url: string | null; label: string; active: boolean }[];
}
