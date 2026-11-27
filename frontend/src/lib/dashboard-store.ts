import { create } from "zustand";

interface DashboardStore {
  lastSyncedAt: string | null;
  setLastSyncedAt: (value: string) => void;
}

export const useDashboardStore = create<DashboardStore>((set) => ({
  lastSyncedAt: null,
  setLastSyncedAt: (value) => set({ lastSyncedAt: value }),
}));
