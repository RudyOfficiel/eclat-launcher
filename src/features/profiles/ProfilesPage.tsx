import { useState } from "react";
import type { FormEvent } from "react";
import {
  Check,
  Copy,
  Pencil,
  Play,
  Plus,
  Trash2,
  TriangleAlert,
  UserRound,
} from "lucide-react";
import { motion } from "motion/react";
import { useNavigate } from "react-router-dom";
import { Badge } from "../../components/ui/Badge";
import { Button } from "../../components/ui/Button";
import { Card } from "../../components/ui/Card";
import {
  Dialog,
  DialogActions,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "../../components/ui/Dialog";
import { Field, Input, Select, Textarea } from "../../components/ui/Input";
import { errorMessage } from "../../lib/ipc";
import { useAppStore } from "../../stores/app";
import { useToastStore } from "../../stores/toasts";
import { profileVersionId } from "../../lib/versionId";
import {
  loaderLabels,
  type LoaderKind,
  type NewProfile,
  type Profile,
} from "../../types";

function formatDate(value: string | null): string {
  if (!value) return "Jamais lancé";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return "—";
  try {
    return new Intl.DateTimeFormat("fr-FR", {
      dateStyle: "medium",
      timeStyle: "short",
    }).format(date);
  } catch {
    return "—";
  }
}

/** Première lettre sûre, même pour un emoji ou un caractère hors BMP. */
function initialOf(name: string | undefined): string {
  const first = Array.from((name ?? "").trim())[0] ?? "É";
  return first.toUpperCase();
}

function ProfileForm({
  profile,
  onClose,
}: {
  profile: Profile | null;
  onClose: () => void;
}) {
  const installedVersions = useAppStore((state) => state.installedVersions);
  const settings = useAppStore((state) => state.settings);
  const createProfile = useAppStore((state) => state.createProfile);
  const updateProfile = useAppStore((state) => state.updateProfile);
  const push = useToastStore((state) => state.push);

  const [name, setName] = useState(profile?.name ?? "");
  const [playerName, setPlayerName] = useState(
    profile?.playerName ?? settings.localUsername,
  );
  const [description, setDescription] = useState(profile?.description ?? "");
  const [mcVersion, setMcVersion] = useState(
    profile?.mcVersion ?? installedVersions[0]?.id ?? "26.4",
  );
  const [loader, setLoader] = useState<LoaderKind>(profile?.loader ?? "vanilla");
  const [ramMb, setRamMb] = useState(profile?.ramMb ?? settings.defaultRamMb);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const installed = installedVersions.some(
    (version) => version.id === mcVersion.trim(),
  );

  async function submit(event: FormEvent) {
    event.preventDefault();
    setError(null);
    if (!name.trim()) {
      setError("Le nom du profil est obligatoire.");
      return;
    }
    const trimmedPlayerName = playerName.trim();
    if (!/^[A-Za-z0-9_]{3,16}$/.test(trimmedPlayerName)) {
      setError(
        "Le pseudo en jeu doit contenir 3 à 16 lettres, chiffres ou tirets bas.",
      );
      return;
    }
    if (!mcVersion.trim()) {
      setError("La version Minecraft est obligatoire.");
      return;
    }
    // On conserve la version de loader existante quand le chargeur et la
    // version Minecraft n'ont pas changé ; sinon elle ne correspondrait plus
    // à aucune version installée. Même logique pour le pseudo.
    const sameLoaderAndVersion =
      profile !== null &&
      profile.loader === loader &&
      profile.mcVersion.trim() === mcVersion.trim();
    const keepPlayerName =
      profile !== null &&
      trimmedPlayerName ===
        (profile.playerName ?? settings.localUsername).trim();
    const input: NewProfile = {
      name: name.trim(),
      playerName:
        keepPlayerName && profile?.playerName === null
          ? null
          : trimmedPlayerName,
      description: description.trim() || null,
      mcVersion: mcVersion.trim(),
      loader,
      loaderVersion:
        loader === "vanilla"
          ? null
          : sameLoaderAndVersion
            ? (profile?.loaderVersion ?? null)
            : null,
      ramMb,
    };
    setBusy(true);
    try {
      if (profile) {
        await updateProfile(profile.id, input);
      } else {
        await createProfile(input);
      }
      push({
        tone: "success",
        title: profile ? "Profil mis à jour" : "Profil créé",
        message: `${input.name} · ${input.mcVersion}`,
      });
      onClose();
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <form onSubmit={submit}>
      <DialogTitle className="font-display text-xl font-semibold">
        {profile ? "Modifier le profil" : "Nouveau profil"}
      </DialogTitle>
      <DialogDescription className="mt-1.5 text-sm leading-relaxed">
        Chaque profil garde son propre dossier de jeu, sa RAM, sa version et
        son pseudo en jeu.
      </DialogDescription>

      <div className="mt-5 space-y-4">
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label="Nom du profil">
            <Input
              value={name}
              onChange={(event) => setName(event.target.value)}
              maxLength={64}
              placeholder="Survie, Créatif, Moddé…"
              aria-invalid={error ? true : undefined}
              autoFocus
            />
          </Field>

          <Field
            label="Pseudo en jeu"
            hint="Le nom affiché dans Minecraft. Modifiable à tout moment."
          >
            <Input
              value={playerName}
              onChange={(event) => setPlayerName(event.target.value)}
              maxLength={16}
              placeholder="Rudy_26"
              aria-invalid={error ? true : undefined}
            />
          </Field>
        </div>

        <Field label="Description" hint="Facultatif, 500 caractères maximum.">
          <Textarea
            value={description}
            onChange={(event) => setDescription(event.target.value)}
            maxLength={500}
            placeholder="À quoi sert ce profil ?"
          />
        </Field>

        <div className="grid gap-4 sm:grid-cols-2">
          <Field
            label="Version Minecraft"
            hint={
              installed
                ? "Version installée sur ce PC."
                : "Cette version n'est pas encore installée. Installe-la depuis l'onglet Versions."
            }
          >
            <Input
              value={mcVersion}
              onChange={(event) => setMcVersion(event.target.value)}
              list="installed-versions"
              placeholder="26.4"
            />
            <datalist id="installed-versions">
              {installedVersions.map((version) => (
                <option key={version.id} value={version.id} />
              ))}
            </datalist>
          </Field>

          <Field label="Chargeur">
            <Select
              value={loader}
              onChange={(event) => setLoader(event.target.value as LoaderKind)}
            >
              {Object.entries(loaderLabels).map(([value, label]) => (
                <option key={value} value={value}>
                  {label}
                </option>
              ))}
            </Select>
          </Field>
        </div>

        {loader !== "vanilla" && (
          <p className="rounded-xl border border-line bg-panel/60 px-3 py-2.5 text-[11.5px] leading-relaxed text-muted">
            {loader === "fabric" || loader === "quilt" ? (
              <>
                Éclat installe {loaderLabels[loader]} automatiquement, avec la
                version la plus récente {loader === "fabric" ? "stable" : "disponible"} pour
                Minecraft {mcVersion.trim() || "choisi"}. Aucune version de loader à
                saisir.
              </>
            ) : (
              <>
                Éclat télécharge l'installateur officiel {loaderLabels[loader]},
                l'exécute avec Java pour Minecraft {mcVersion.trim() || "choisi"}, puis
                prépare le lancement. La version la plus récente est choisie
                automatiquement. L'installation peut prendre plusieurs minutes.
              </>
            )}
          </p>
        )}

        <Field
          label={`RAM allouée · ${(ramMb / 1024).toLocaleString("fr-FR", { maximumFractionDigits: 1 })} Go (${ramMb} Mo)`}
          hint="Entre 1 Go et 64 Go. 4 Go suffisent pour Vanilla."
        >
          <input
            type="range"
            min={1024}
            max={65536}
            step={512}
            value={ramMb}
            onChange={(event) => setRamMb(Number(event.target.value))}
            aria-label={`RAM allouée : ${ramMb} Mo`}
            className="h-2 w-full cursor-pointer accent-accent"
          />
        </Field>

        {error && (
          <p
            role="alert"
            aria-live="assertive"
            className="rounded-xl border border-danger/20 bg-danger/10 px-3 py-2.5 text-[12px] text-danger"
          >
            {error}
          </p>
        )}
      </div>

      <DialogActions>
        <DialogClose asChild>
          <Button variant="secondary" size="sm" disabled={busy}>
            Annuler
          </Button>
        </DialogClose>
        <Button type="submit" variant="primary" size="sm" disabled={busy}>
          {busy ? "Enregistrement…" : profile ? "Enregistrer" : "Créer le profil"}
        </Button>
      </DialogActions>
    </form>
  );
}

export function ProfilesPage() {
  const profiles = useAppStore((state) => state.profiles);
  const settings = useAppStore((state) => state.settings);
  const activeProfile = useAppStore((state) => state.activeProfile);
  const installedVersions = useAppStore((state) => state.installedVersions);
  const setActiveProfile = useAppStore((state) => state.setActiveProfile);
  const deleteProfile = useAppStore((state) => state.deleteProfile);
  const duplicateProfile = useAppStore((state) => state.duplicateProfile);
  const push = useToastStore((state) => state.push);
  const navigate = useNavigate();

  const [creating, setCreating] = useState(false);
  const [editing, setEditing] = useState<Profile | null>(null);
  const [deleting, setDeleting] = useState<Profile | null>(null);
  const [busyIds, setBusyIds] = useState<Set<string>>(() => new Set());

  function markBusy(id: string, busy: boolean) {
    setBusyIds((previous) => {
      const next = new Set(previous);
      if (busy) next.add(id);
      else next.delete(id);
      return next;
    });
  }

  async function activate(profile: Profile): Promise<boolean> {
    markBusy(profile.id, true);
    try {
      await setActiveProfile(profile.id);
      push({
        tone: "success",
        title: "Profil actif",
        message: `${profile.name} est maintenant sélectionné.`,
      });
      return true;
    } catch (error) {
      push({
        tone: "error",
        title: "Impossible d'activer le profil",
        message: errorMessage(error),
      });
      return false;
    } finally {
      markBusy(profile.id, false);
    }
  }

  async function play(profile: Profile) {
    if (await activate(profile)) {
      navigate("/");
    }
  }

  async function duplicate(profile: Profile) {
    markBusy(profile.id, true);
    try {
      const copy = await duplicateProfile(profile.id);
      push({
        tone: "success",
        title: "Profil dupliqué",
        message: `${copy.name} a été créé.`,
      });
    } catch (error) {
      push({
        tone: "error",
        title: "Duplication impossible",
        message: errorMessage(error),
      });
    } finally {
      markBusy(profile.id, false);
    }
  }

  async function confirmDelete() {
    if (!deleting) return;
    const deletingId = deleting.id;
    markBusy(deletingId, true);
    try {
      const report = await deleteProfile(deletingId);
      const removed: string[] = [];
      if (report.removedInstance) removed.push("dossier de jeu (mondes, mods, options)");
      if (report.removedBackups) removed.push("sauvegardes");
      if (report.removedVersions.length > 0) {
        removed.push(
          `${report.removedVersions.length} version${report.removedVersions.length > 1 ? "s" : ""} de Minecraft ou de loader`,
        );
      }
      push({
        tone: "success",
        title: "Profil supprimé",
        message:
          removed.length > 0
            ? `Toutes les données de ${deleting.name} ont été supprimées : ${removed.join(", ")}.`
            : `${deleting.name} a été retiré.`,
      });
      setDeleting(null);
    } catch (error) {
      push({
        tone: "error",
        title: "Suppression impossible",
        message: errorMessage(error),
      });
    } finally {
      markBusy(deletingId, false);
    }
  }

  return (
    <motion.div
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}
      className="space-y-6"
    >
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="font-display text-2xl font-semibold tracking-tight">
              Profils
            </h1>
          </div>
          <p className="mt-2 max-w-2xl text-sm leading-relaxed text-muted">
            Sépare tes mondes, versions et réglages. Chaque profil possède son
            propre dossier dans <code className="text-text">instances/</code> et
            son propre pseudo en jeu, modifiable à tout moment.
          </p>
        </div>
        <Button variant="primary" onClick={() => setCreating(true)}>
          <Plus className="h-4 w-4" />
          Nouveau profil
        </Button>
      </header>

      {profiles.length === 0 ? (
        <Card className="flex flex-col items-center justify-center p-10 text-center">
          <UserRound className="h-8 w-8 text-subtle" />
          <p className="mt-3 font-display text-base font-semibold">
            Aucun profil
          </p>
          <p className="mt-1 max-w-sm text-sm text-muted">
            Crée un premier profil pour choisir une version et lancer le jeu.
          </p>
          <Button className="mt-5" variant="primary" onClick={() => setCreating(true)}>
            <Plus className="h-4 w-4" />
            Créer un profil
          </Button>
        </Card>
      ) : (
        <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
          {profiles.map((profile) => {
            const isActive = activeProfile?.id === profile.id;
            const expectedVersionId = profileVersionId(profile);
            const isInstalled =
              expectedVersionId !== null &&
              installedVersions.some(
                (version) => version.id === expectedVersionId,
              );
            const busy = busyIds.has(profile.id);
            return (
              <Card
                key={profile.id}
                className={
                  isActive
                    ? "card-hover relative overflow-hidden border-accent/30 p-5"
                    : "card-hover relative overflow-hidden p-5"
                }
              >
                {isActive && (
                  <span className="absolute inset-x-0 top-0 h-0.5 bg-gradient-to-r from-accent to-transparent" />
                )}
                <div className="flex items-start gap-3">
                  <div className="grid h-11 w-11 shrink-0 place-items-center rounded-2xl border border-white/10 bg-gradient-to-br from-accent to-[#e5761a] font-display text-base font-bold text-accent-contrast shadow-lg">
                    {initialOf(profile.name)}
                  </div>
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-1.5">
                      <h2 className="truncate font-display text-[15px] font-semibold">
                        {profile.name}
                      </h2>
                      {isActive && (
                        <Badge variant="accent">
                          <Check className="h-3 w-3" />
                          Actif
                        </Badge>
                      )}
                    </div>
                    <p className="mt-1 line-clamp-2 min-h-[32px] text-[12px] leading-relaxed text-muted">
                      {profile.description || "Aucune description."}
                    </p>
                  </div>
                </div>

                <div className="mt-4 flex flex-wrap gap-1.5">
                  <Badge>{profile.mcVersion}</Badge>
                  <Badge>{loaderLabels[profile.loader]}</Badge>
                  <Badge variant="outline">{profile.ramMb} Mo</Badge>
                  <Badge variant={isInstalled ? "success" : "warning"}>
                    {isInstalled ? "Version installée" : "Version non installée"}
                  </Badge>
                </div>

                <p className="mt-3 text-[11px] text-subtle">
                  Pseudo en jeu :{" "}
                  <span className="font-medium text-muted">
                    {profile.playerName ?? settings.localUsername}
                  </span>
                </p>
                <p className="mt-1 text-[11px] text-subtle">
                  Dernière partie : {formatDate(profile.lastPlayedAt)}
                </p>

                <div className="mt-4 flex flex-wrap items-center gap-1.5 border-t border-line pt-3">
                  {!isActive && (
                    <Button
                      size="sm"
                      variant="secondary"
                      disabled={busy}
                      onClick={() => void activate(profile)}
                    >
                      Activer
                    </Button>
                  )}
                  <Button
                    size="sm"
                    variant="primary"
                    disabled={busy}
                    onClick={() => void play(profile)}
                  >
                    <Play className="h-3.5 w-3.5 fill-current" />
                    Jouer
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    disabled={busy}
                    onClick={() => setEditing(profile)}
                    aria-label={`Modifier ${profile.name}`}
                  >
                    <Pencil className="h-3.5 w-3.5" />
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    disabled={busy}
                    onClick={() => void duplicate(profile)}
                    aria-label={`Dupliquer ${profile.name}`}
                  >
                    <Copy className="h-3.5 w-3.5" />
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    disabled={busy || profiles.length <= 1}
                    onClick={() => setDeleting(profile)}
                    aria-label={`Supprimer ${profile.name}`}
                    className="text-danger hover:bg-danger/10 hover:text-danger"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </Button>
                </div>
              </Card>
            );
          })}
        </div>
      )}

      <Dialog open={creating} onOpenChange={setCreating}>
        <DialogContent className="w-[min(92vw,560px)]">
          <ProfileForm profile={null} onClose={() => setCreating(false)} />
        </DialogContent>
      </Dialog>

      <Dialog
        open={editing !== null}
        onOpenChange={(open) => {
          if (!open) setEditing(null);
        }}
      >
        <DialogContent className="w-[min(92vw,560px)]">
          {editing && (
            <ProfileForm
              profile={editing}
              onClose={() => setEditing(null)}
            />
          )}
        </DialogContent>
      </Dialog>

      <Dialog
        open={deleting !== null}
        onOpenChange={(open) => {
          if (!open && deleting && busyIds.has(deleting.id)) return;
          if (!open) setDeleting(null);
        }}
      >
        <DialogContent hideClose={deleting ? busyIds.has(deleting.id) : false}>
          <div className="flex items-center gap-2.5">
            <span className="grid h-9 w-9 place-items-center rounded-xl border border-danger/25 bg-danger/10 text-danger">
              <TriangleAlert className="h-4 w-4" />
            </span>
            <DialogTitle className="font-display text-xl font-semibold">
              Supprimer ce profil ?
            </DialogTitle>
          </div>
          <DialogDescription className="mt-3 text-sm leading-relaxed">
            {deleting?.name} sera supprimé définitivement. Éclat effacera son
            dossier de jeu (mondes, mods, options), ses sauvegardes et les
            versions de Minecraft ou de loader installées uniquement pour lui.
            Les versions encore utilisées par un autre profil sont conservées.
            Cette action est irréversible.
          </DialogDescription>
          <DialogActions>
            <DialogClose asChild>
              <Button
                variant="secondary"
                size="sm"
                disabled={deleting ? busyIds.has(deleting.id) : false}
              >
                Annuler
              </Button>
            </DialogClose>
            <Button
              variant="danger"
              size="sm"
              disabled={deleting ? busyIds.has(deleting.id) : false}
              onClick={() => void confirmDelete()}
            >
              <Trash2 className="h-3.5 w-3.5" />
              Supprimer définitivement
            </Button>
          </DialogActions>
        </DialogContent>
      </Dialog>
    </motion.div>
  );
}
