import { isTauri } from '@tauri-apps/api/core'
import { loadContentProgress, saveContentProgress } from '../../collections/api/contentProgress'
import { toAppIpcError } from '../../../shared/api/ipcError'
import { CITY_STORIES, validateCityStories } from './cityStories'
import {
  CITY_CAMPAIGN_PROGRESS_ID,
  createEmptyCityCampaign,
  createInstallationSeed,
  isValidCityCampaignProgress,
  type CityCampaignProgress,
} from './cityCampaign'

export function initializeCityCampaign(): Promise<CityCampaignProgress | null> {
  return initialize()
}

async function initialize(): Promise<CityCampaignProgress | null> {
  if (!isTauri()) return null
  if (!validateCityStories(CITY_STORIES)) throw new Error('Paket Petualangan Kota tidak valid.')
  try {
    const stored = await loadContentProgress<CityCampaignProgress | null>(CITY_CAMPAIGN_PROGRESS_ID, null)
    if (stored) {
      if (!isValidCityCampaignProgress(CITY_STORIES, stored)) throw new Error('Data Petualangan Kota rusak atau berasal dari versi konten yang tidak didukung.')
      return stored
    }
    const campaign = createEmptyCityCampaign(CITY_STORIES, createInstallationSeed(crypto.getRandomValues(new Uint32Array(1))))
    await saveContentProgress(CITY_CAMPAIGN_PROGRESS_ID, campaign)
    return campaign
  } catch (error) {
    throw toAppIpcError(error, 'Petualangan Kota gagal disiapkan secara offline.')
  }
}
