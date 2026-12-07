import type { CityStorySummary } from './cityCampaign'

export const CITY_STORIES_PACKAGE_VERSION = 1

export interface CityStory extends CityStorySummary {
  country: string
  artwork: 'obelisk' | 'tower' | 'temple' | 'palace' | 'harbour' | 'gate' | 'cathedral' | 'dome' | 'bridge' | 'ruins' | 'mountain' | 'opera' | 'statue' | 'pyramid' | 'canal' | 'clock' | 'sign' | 'market'
  hue: number
}

// Draft roster for review; the complete offline package uses original vector scenes.
export const CITY_STORIES: CityStory[] = [
  { id: 'jakarta', name: 'Jakarta', country: 'Indonesia', continent: 'Asia', landmark: 'Monumen Nasional', artwork: 'obelisk', hue: 184 },
  { id: 'tokyo', name: 'Tokyo', country: 'Jepang', continent: 'Asia', landmark: 'Tokyo Tower', artwork: 'tower', hue: 349 },
  { id: 'kyoto', name: 'Kyoto', country: 'Jepang', continent: 'Asia', landmark: 'Kiyomizu-dera', artwork: 'temple', hue: 18 },
  { id: 'seoul', name: 'Seoul', country: 'Korea Selatan', continent: 'Asia', landmark: 'N Seoul Tower', artwork: 'tower', hue: 216 },
  { id: 'beijing', name: 'Beijing', country: 'Tiongkok', continent: 'Asia', landmark: 'Kota Terlarang', artwork: 'palace', hue: 4 },
  { id: 'shanghai', name: 'Shanghai', country: 'Tiongkok', continent: 'Asia', landmark: 'Oriental Pearl Tower', artwork: 'tower', hue: 334 },
  { id: 'hong-kong', name: 'Hong Kong', country: 'Tiongkok', continent: 'Asia', landmark: 'Victoria Harbour', artwork: 'harbour', hue: 201 },
  { id: 'singapore', name: 'Singapura', country: 'Singapura', continent: 'Asia', landmark: 'Marina Bay Sands', artwork: 'harbour', hue: 168 },
  { id: 'bangkok', name: 'Bangkok', country: 'Thailand', continent: 'Asia', landmark: 'Wat Arun', artwork: 'temple', hue: 43 },
  { id: 'hanoi', name: 'Hanoi', country: 'Vietnam', continent: 'Asia', landmark: 'Pagoda Satu Pilar', artwork: 'temple', hue: 102 },
  { id: 'ho-chi-minh-city', name: 'Ho Chi Minh City', country: 'Vietnam', continent: 'Asia', landmark: 'Pasar Bến Thành', artwork: 'market', hue: 14 },
  { id: 'manila', name: 'Manila', country: 'Filipina', continent: 'Asia', landmark: 'Intramuros', artwork: 'gate', hue: 31 },
  { id: 'kuala-lumpur', name: 'Kuala Lumpur', country: 'Malaysia', continent: 'Asia', landmark: 'Menara Kembar Petronas', artwork: 'tower', hue: 195 },
  { id: 'delhi', name: 'New Delhi', country: 'India', continent: 'Asia', landmark: 'India Gate', artwork: 'gate', hue: 25 },
  { id: 'jaipur', name: 'Jaipur', country: 'India', continent: 'Asia', landmark: 'Hawa Mahal', artwork: 'palace', hue: 341 },
  { id: 'dubai', name: 'Dubai', country: 'Uni Emirat Arab', continent: 'Asia', landmark: 'Burj Khalifa', artwork: 'tower', hue: 34 },
  { id: 'istanbul', name: 'Istanbul', country: 'Turki', continent: 'Asia', landmark: 'Hagia Sophia', artwork: 'dome', hue: 12 },
  { id: 'cairo', name: 'Kairo', country: 'Mesir', continent: 'Afrika', landmark: 'Piramida Giza', artwork: 'pyramid', hue: 42 },
  { id: 'marrakech', name: 'Marrakesh', country: 'Maroko', continent: 'Afrika', landmark: 'Masjid Koutoubia', artwork: 'tower', hue: 11 },
  { id: 'nairobi', name: 'Nairobi', country: 'Kenya', continent: 'Afrika', landmark: 'KICC', artwork: 'tower', hue: 100 },
  { id: 'cape-town', name: 'Cape Town', country: 'Afrika Selatan', continent: 'Afrika', landmark: 'Table Mountain', artwork: 'mountain', hue: 188 },
  { id: 'london', name: 'London', country: 'Britania Raya', continent: 'Eropa', landmark: 'Big Ben', artwork: 'clock', hue: 205 },
  { id: 'paris', name: 'Paris', country: 'Prancis', continent: 'Eropa', landmark: 'Menara Eiffel', artwork: 'tower', hue: 224 },
  { id: 'rome', name: 'Roma', country: 'Italia', continent: 'Eropa', landmark: 'Colosseum', artwork: 'ruins', hue: 28 },
  { id: 'venice', name: 'Venesia', country: 'Italia', continent: 'Eropa', landmark: 'Jembatan Rialto', artwork: 'bridge', hue: 174 },
  { id: 'barcelona', name: 'Barcelona', country: 'Spanyol', continent: 'Eropa', landmark: 'Sagrada Família', artwork: 'cathedral', hue: 8 },
  { id: 'madrid', name: 'Madrid', country: 'Spanyol', continent: 'Eropa', landmark: 'Istana Kerajaan Madrid', artwork: 'palace', hue: 355 },
  { id: 'amsterdam', name: 'Amsterdam', country: 'Belanda', continent: 'Eropa', landmark: 'Rumah Kanal', artwork: 'canal', hue: 193 },
  { id: 'berlin', name: 'Berlin', country: 'Jerman', continent: 'Eropa', landmark: 'Gerbang Brandenburg', artwork: 'gate', hue: 42 },
  { id: 'prague', name: 'Praha', country: 'Ceko', continent: 'Eropa', landmark: 'Jembatan Charles', artwork: 'bridge', hue: 258 },
  { id: 'vienna', name: 'Wina', country: 'Austria', continent: 'Eropa', landmark: 'Katedral Santo Stefanus', artwork: 'cathedral', hue: 18 },
  { id: 'athens', name: 'Athena', country: 'Yunani', continent: 'Eropa', landmark: 'Parthenon', artwork: 'temple', hue: 201 },
  { id: 'lisbon', name: 'Lisbon', country: 'Portugal', continent: 'Eropa', landmark: 'Menara Belém', artwork: 'tower', hue: 30 },
  { id: 'moscow', name: 'Moskow', country: 'Rusia', continent: 'Eropa', landmark: 'Katedral Santo Basil', artwork: 'dome', hue: 2 },
  { id: 'st-petersburg', name: 'Saint Petersburg', country: 'Rusia', continent: 'Eropa', landmark: 'Museum Hermitage', artwork: 'palace', hue: 195 },
  { id: 'copenhagen', name: 'Kopenhagen', country: 'Denmark', continent: 'Eropa', landmark: 'Nyhavn', artwork: 'canal', hue: 350 },
  { id: 'oslo', name: 'Oslo', country: 'Norwegia', continent: 'Eropa', landmark: 'Gedung Opera Oslo', artwork: 'opera', hue: 205 },
  { id: 'new-york', name: 'New York', country: 'Amerika Serikat', continent: 'Amerika', landmark: 'Patung Liberty', artwork: 'statue', hue: 197 },
  { id: 'washington-dc', name: 'Washington, D.C.', country: 'Amerika Serikat', continent: 'Amerika', landmark: 'Gedung Capitol', artwork: 'dome', hue: 41 },
  { id: 'san-francisco', name: 'San Francisco', country: 'Amerika Serikat', continent: 'Amerika', landmark: 'Golden Gate Bridge', artwork: 'bridge', hue: 11 },
  { id: 'los-angeles', name: 'Los Angeles', country: 'Amerika Serikat', continent: 'Amerika', landmark: 'Hollywood Sign', artwork: 'sign', hue: 49 },
  { id: 'mexico-city', name: 'Mexico City', country: 'Meksiko', continent: 'Amerika', landmark: 'Angel of Independence', artwork: 'obelisk', hue: 133 },
  { id: 'havana', name: 'Havana', country: 'Kuba', continent: 'Amerika', landmark: 'El Capitolio', artwork: 'dome', hue: 182 },
  { id: 'rio-de-janeiro', name: 'Rio de Janeiro', country: 'Brasil', continent: 'Amerika', landmark: 'Christ the Redeemer', artwork: 'statue', hue: 125 },
  { id: 'buenos-aires', name: 'Buenos Aires', country: 'Argentina', continent: 'Amerika', landmark: 'Obelisk Buenos Aires', artwork: 'obelisk', hue: 205 },
  { id: 'lima', name: 'Lima', country: 'Peru', continent: 'Amerika', landmark: 'Basilika Katedral Lima', artwork: 'cathedral', hue: 31 },
  { id: 'cusco', name: 'Cusco', country: 'Peru', continent: 'Amerika', landmark: 'Machu Picchu', artwork: 'mountain', hue: 90 },
  { id: 'sydney', name: 'Sydney', country: 'Australia', continent: 'Oseania', landmark: 'Sydney Opera House', artwork: 'opera', hue: 198 },
  { id: 'melbourne', name: 'Melbourne', country: 'Australia', continent: 'Oseania', landmark: 'Flinders Street Station', artwork: 'clock', hue: 34 },
  { id: 'auckland', name: 'Auckland', country: 'Selandia Baru', continent: 'Oseania', landmark: 'Sky Tower', artwork: 'tower', hue: 182 },
]

export function validateCityStories(stories: CityStory[]): boolean {
  return stories.length === 50 && new Set(stories.map((story) => story.id)).size === 50 &&
    new Set(stories.map((story) => story.name)).size === 50 &&
    new Set(stories.map((story) => story.continent)).size >= 5 &&
    stories.every((story) => story.id.trim().length > 0 && story.name.trim().length > 0 && story.landmark.trim().length > 0 &&
      story.country.trim().length > 0 && Number.isInteger(story.hue) && story.hue >= 0 && story.hue <= 360 &&
      ['obelisk', 'tower', 'temple', 'palace', 'harbour', 'gate', 'cathedral', 'dome', 'bridge', 'ruins', 'mountain', 'opera', 'statue', 'pyramid', 'canal', 'clock', 'sign', 'market'].includes(story.artwork))
}
