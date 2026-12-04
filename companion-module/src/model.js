/** Deckstride remote-control status (docs/interfaces/remote-control.md, api 1). */
export const API_VERSION = 1

export function normalize(data) {
	if (!data || typeof data !== 'object') throw new Error('Invalid Deckstride status response')
	if (data.api !== API_VERSION) throw new Error(`Unsupported Deckstride remote-control api ${data.api}`)
	const count = (field) => {
		const value = Number(data[field])
		if (!Number.isInteger(value) || value < 0) throw new Error(`Invalid Deckstride field: ${field}`)
		return value
	}
	const optionalCount = (field) => {
		if (data[field] == null) return null
		const value = Number(data[field])
		return Number.isInteger(value) && value >= 0 ? value : null
	}
	const total = count('totalSlides')
	const current = count('currentSlide')
	if (current > total) throw new Error('Invalid Deckstride field: currentSlide')
	return {
		appVersion: typeof data.appVersion === 'string' ? data.appVersion : '',
		ready: data.ready === true,
		loading: data.loading === true,
		documentLoaded: data.documentLoaded === true,
		documentName: typeof data.documentName === 'string' ? data.documentName : '',
		currentSlide: current,
		totalSlides: total,
		displayedSlide: optionalCount('displayedSlide'),
		blanked: data.blanked === true,
		outputs: optionalCount('outputs') ?? 0,
		displayTrial: data.displayTrial === true,
		timerMode: data.timerMode === 'countdown' ? 'countdown' : 'elapsed',
		timerRunning: data.timerRunning === true,
		timerWaiting: data.timerWaiting === true,
		timerSeconds: optionalCount('timerSeconds') ?? 0,
		timerLimitSeconds: optionalCount('timerLimitSeconds'),
		autoplay: data.autoplay === true,
		autoplaySeconds: Number.isFinite(Number(data.autoplaySeconds)) ? Number(data.autoplaySeconds) : null,
		autoplayLoop: data.autoplayLoop === true,
		zoomed: data.zoomed === true,
		annotations: optionalCount('annotations') ?? 0,
	}
}

const BUTTON_NAME_LENGTH = 18

function shorten(text) {
	return text.length > BUTTON_NAME_LENGTH ? `${text.slice(0, BUTTON_NAME_LENGTH - 1).trimEnd()}…` : text
}

/** Document name without a PDF extension, shortened for a button. */
export function documentLabel(name) {
	const bare = (name ?? '').replace(/\.pdf$/i, '')
	return bare ? shorten(bare) : 'No document'
}

/** `MM:SS`, or `H:MM:SS` from one hour. */
export function formatClock(seconds) {
	if (seconds == null || !Number.isFinite(seconds)) return '--:--'
	const s = Math.max(0, Math.floor(seconds))
	const hours = Math.floor(s / 3600)
	const mm = String(Math.floor(s / 60) % 60).padStart(2, '0')
	const ss = String(s % 60).padStart(2, '0')
	return hours > 0 ? `${hours}:${mm}:${ss}` : `${mm}:${ss}`
}

export function timeParts(seconds) {
	if (seconds == null || !Number.isFinite(seconds)) return { hh: '--', mm: '--', ss: '--' }
	const s = Math.max(0, Math.floor(seconds))
	return {
		hh: String(Math.floor(s / 3600)).padStart(2, '0'),
		mm: String(Math.floor(s / 60) % 60).padStart(2, '0'),
		ss: String(s % 60).padStart(2, '0'),
	}
}

/** Countdown at or below `seconds` left (never for elapsed timers). */
export function countdownBelow(state, seconds) {
	return !!state && state.timerMode === 'countdown' && state.timerSeconds <= seconds
}

function timerStateLabel(state) {
	if (!state) return 'Offline'
	if (state.timerRunning) return '▶ Running'
	if (state.timerWaiting) return 'Ready'
	if (state.timerMode === 'countdown' && state.timerSeconds === 0) return 'Time up'
	return 'Ⅱ Paused'
}

function outputLabel(state) {
	if (!state) return 'Offline'
	if (state.blanked) return 'BLANK'
	if (!state.documentLoaded) return 'No document'
	return state.outputs > 0 ? 'LIVE' : 'No screen'
}

export function values(state) {
	const ready = !!state
	const loaded = ready && state.documentLoaded && state.totalSlides > 0
	const next = loaded && state.currentSlide < state.totalSlides ? state.currentSlide + 1 : null
	return {
		...Object.fromEntries(Object.entries(timeParts(state?.timerSeconds)).map(([part, v]) => [`timer_${part}`, v])),
		connected: ready,
		app_version: state?.appVersion ?? '',
		document_name: state?.documentName ?? '',
		document_label: ready ? (state.loading ? 'Loading…' : documentLabel(state.documentName)) : 'Offline',
		current_slide: loaded ? state.currentSlide : null,
		total_slides: ready ? state.totalSlides : null,
		slide_counter: loaded ? `${state.currentSlide}/${state.totalSlides}` : '--/--',
		next_slide: next,
		next_slide_label: loaded ? (next == null ? 'End' : `Slide ${next}`) : '--',
		displayed_slide: state?.displayedSlide ?? null,
		slide_progress: loaded ? Math.round((state.currentSlide / state.totalSlides) * 1000) / 10 : 0,
		blanked: state?.blanked ?? null,
		output_label: outputLabel(state),
		outputs: state?.outputs ?? null,
		timer: ready ? formatClock(state.timerSeconds) : '--:--',
		timer_title: ready ? (state.timerMode === 'countdown' ? 'Countdown' : 'Elapsed') : 'Timer',
		timer_state_label: timerStateLabel(state),
		autoplay_label: ready ? (state.autoplay ? 'On' : 'Off') : 'Offline',
		autoplay_seconds: state?.autoplaySeconds ?? null,
		annotations: state?.annotations ?? null,
	}
}
