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

export type AssetCondition = 'good' | 'fair' | 'damaged' | 'retired';
export type AssetStatus = 'available' | 'assigned' | 'maintenance' | 'archived';
export interface AssetCategoryOption {
    id: number;
    name: string;
    is_active: boolean;
}

export interface AssetUserOption {
    id: number;
    name: string;
    email: string;
    is_active: boolean;
}

export interface Asset {
    id: number;
    asset_code: string;
    name: string;
    asset_category_id: number;
    brand: string | null;
    model: string | null;
    serial_number: string | null;
    purchase_date: string | null;
    warranty_until: string | null;
    condition: AssetCondition;
    status: AssetStatus;
    location_id: number | null;
    notes: string | null;
    created_at: string;
    updated_at: string;
    asset_category?: AssetCategoryOption;
    location?: { id: number; name: string; is_active: boolean } | null;
    active_assignments?: { id: number; user_id: number; user?: { id: number; name: string } }[];
}
