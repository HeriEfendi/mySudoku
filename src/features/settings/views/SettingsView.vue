<script setup lang="ts">
import { isTauri } from '@tauri-apps/api/core'
import { ref } from 'vue'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { useThemePreference, type ThemePreference } from '../../../shared/theme/themePreference'
import ConfirmDialog from '../../../shared/ui/ConfirmDialog.vue'
import StatusBanner from '../../../shared/ui/StatusBanner.vue'
import ThemeSelector from '../../../shared/ui/ThemeSelector.vue'
import DesktopWindowControls from '../../../shared/window/DesktopWindowControls.vue'
import { deleteActiveGame } from '../../classic/api/gameStorage'

const { currentTheme, systemPrefersDark, updateThemePreference } = useThemePreference()
const statusMessage = ref('')
const errorMessage = ref('')
const showDeleteConfirm = ref(false)
const isSavingTheme = ref(false)
const isDesktop = !/Android|iPhone|iPad|iPod/i.test(navigator.userAgent)

async function handleThemeChange(theme: ThemePreference) {
  errorMessage.value = ''
  statusMessage.value = ''
  isSavingTheme.value = true
  try {
    await updateThemePreference(theme)
    statusMessage.value = 'Preferensi tema diperbarui.'
  } catch (error) {
    errorMessage.value = toAppIpcError(error, 'Preferensi tema gagal disimpan.').message
  } finally {
    isSavingTheme.value = false
  }
}

async function confirmDeleteClassic() {
  showDeleteConfirm.value = false
  errorMessage.value = ''
  statusMessage.value = ''
  if (!isTauri()) {
    statusMessage.value = 'Mode pratinjau browser tidak memakai basis data SQLite.'
    return
  }
  try {
    await deleteActiveGame('classic')
    statusMessage.value = 'Progres permainan Classic aktif telah dihapus dari perangkat ini.'
  } catch (error) {
    errorMessage.value = toAppIpcError(error, 'Progres permainan gagal dihapus.').message
  }
}
</script>

<template>
  <div class="settings-page">
    <StatusBanner v-if="errorMessage" kind="error" :message="errorMessage" />
    <StatusBanner v-else-if="statusMessage" kind="success" :message="statusMessage" />

    <section class="panel-card">
      <h2>Tema Tampilan</h2>
      <p class="panel-desc">
        Pilih tampilan Terang, Gelap, atau Ikuti Sistem. Pengaturan disimpan lokal di perangkat.
      </p>
      <ThemeSelector
        :model-value="currentTheme"
        :system-prefers-dark="systemPrefersDark"
        :disabled="isSavingTheme"
        @update:model-value="handleThemeChange"
      />
    </section>

    <section v-if="isTauri() && isDesktop" class="panel-card">
      <h2>Jendela Desktop</h2>
      <p class="panel-desc">Atur posisi jendela saat bekerja di desktop. Kontrol ini tidak ditampilkan saat bermain.</p>
      <DesktopWindowControls />
    </section>

    <section class="panel-card">
      <h2>Penyimpanan Lokal</h2>
      <p class="panel-desc">
        Progres permainan, statistik, dan preferensi disimpan lokal di SQLite perangkat tanpa
        cadangan cloud. Menghapus data aplikasi di sistem operasi akan menghapus progres Anda.
      </p>
      <div class="settings-actions">
        <button type="button" class="danger-button" @click="showDeleteConfirm = true">
          Hapus progres Classic aktif
        </button>
        <RouterLink class="secondary-link" to="/lab">Buka Laboratorium Generator</RouterLink>
      </div>
    </section>

    <ConfirmDialog
      :open="showDeleteConfirm"
      title="Hapus progres Classic aktif?"
      message="Permainan Classic yang sedang berjalan akan dihapus dari perangkat ini. Statistik yang sudah selesai tetap tersimpan."
      confirm-label="Hapus progres"
      cancel-label="Batal"
      :danger="true"
      @confirm="confirmDeleteClassic"
      @cancel="showDeleteConfirm = false"
    />
  </div>
</template>

<style scoped>
.settings-page {
  display: grid;
  gap: 1.15rem;
}

.panel-card {
  padding: clamp(1rem, 3vw, 1.45rem);
  border: 1px solid var(--color-line);
  border-radius: var(--radius-lg);
  background: var(--color-surface);
  box-shadow: var(--shadow-card);
}

.panel-card h2 {
  margin: 0 0 0.4rem;
  font-size: 1.15rem;
}

.panel-desc {
  margin: 0 0 1rem;
  color: var(--color-ink-muted);
  font-size: 0.9rem;
  line-height: 1.5;
}

.settings-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.75rem;
}

.danger-button,
.secondary-link {
  display: inline-flex;
  min-height: 2.75rem;
  align-items: center;
  padding: 0.55rem 1rem;
  border-radius: var(--radius-sm);
  font-weight: 700;
  text-decoration: none;
}

.danger-button {
  border: 1px solid var(--color-danger);
  background: var(--color-danger-soft);
  color: var(--color-danger);
}

.secondary-link {
  border: 1px solid var(--color-line);
  background: var(--color-surface);
  color: var(--color-ink);
}
</style>
