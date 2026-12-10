import { Dialog, DialogContent, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useUiStore } from "@/store/ui";
import { t } from "@/i18n/de";
import { AppearanceSettings } from "./AppearanceSettings";
import { LibraryFolderPicker } from "./LibraryFolderPicker";
import { SlicerSettings } from "./SlicerSettings";

export function SettingsDialog() {
  const { settingsOpen, setSettingsOpen } = useUiStore();
  return (
    <Dialog open={settingsOpen} onOpenChange={setSettingsOpen}>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t.settings.title}</DialogTitle>
        </DialogHeader>
        <Tabs defaultValue="general">
          <TabsList>
            <TabsTrigger value="general">{t.settings.general}</TabsTrigger>
            <TabsTrigger value="library">{t.settings.library}</TabsTrigger>
            <TabsTrigger value="slicers">{t.settings.slicers}</TabsTrigger>
          </TabsList>
          <TabsContent value="general" className="pt-3">
            <AppearanceSettings />
          </TabsContent>
          <TabsContent value="library" className="pt-3">
            <LibraryFolderPicker />
          </TabsContent>
          <TabsContent value="slicers" className="pt-3">
            <SlicerSettings />
          </TabsContent>
        </Tabs>
      </DialogContent>
    </Dialog>
  );
}
