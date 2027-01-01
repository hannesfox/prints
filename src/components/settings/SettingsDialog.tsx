import { Dialog, DialogContent, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n";
import { AppearanceSettings } from "./AppearanceSettings";
import { BackupSettings } from "./BackupSettings";
import { CostSettings } from "./CostSettings";
import { LanguageSettings } from "./LanguageSettings";
import { LibraryFolderPicker } from "./LibraryFolderPicker";
import { SlicerSettings } from "./SlicerSettings";
import { LibraryMaintenance } from "./LibraryMaintenance";
import { StorageSettings } from "./StorageSettings";
import { UpdateSettings } from "./UpdateSettings";
import { Button } from "@/components/ui/button";
import { useOpenLogs } from "@/hooks/useStorage";

function LogsSection() {
  const logs = useOpenLogs();
  return (
    <div className="flex items-center justify-between border-t pt-4">
      <span className="text-sm font-medium">{t.logs.title}</span>
      <Button variant="outline" size="sm" onClick={() => logs.mutate()}>
        {t.logs.open}
      </Button>
    </div>
  );
}

export function SettingsDialog() {
  const { settingsOpen, setSettingsOpen } = useUiStore();
  return (
    <Dialog open={settingsOpen} onOpenChange={setSettingsOpen}>
      <DialogContent className="max-h-[calc(100vh-3rem)] overflow-y-auto sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t.settings.title}</DialogTitle>
        </DialogHeader>
        <Tabs defaultValue="general">
          <TabsList>
            <TabsTrigger value="general">{t.settings.general}</TabsTrigger>
            <TabsTrigger value="library">{t.settings.library}</TabsTrigger>
            <TabsTrigger value="slicers">{t.settings.slicers}</TabsTrigger>
            <TabsTrigger value="storage">{t.settings.storage}</TabsTrigger>
          </TabsList>
          <TabsContent value="general" className="space-y-4 pt-3">
            <AppearanceSettings />
            <LanguageSettings />
            <UpdateSettings />
            <CostSettings />
            <LogsSection />
          </TabsContent>
          <TabsContent value="library" className="space-y-4 pt-3">
            <LibraryFolderPicker />
            <LibraryMaintenance />
            <BackupSettings />
          </TabsContent>
          <TabsContent value="slicers" className="pt-3">
            <SlicerSettings />
          </TabsContent>
          <TabsContent value="storage" className="pt-3">
            <StorageSettings />
          </TabsContent>
        </Tabs>
      </DialogContent>
    </Dialog>
  );
}
