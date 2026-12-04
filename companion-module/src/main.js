import { InstanceBase, InstanceStatus } from '@companion-module/base'
import { countdownBelow, normalize, values } from './model.js'
import { colors, presets } from './presets.js'

const CONTROL_REFUSALS = {
	not_ready: 'Deckstride is still starting',
	no_document: 'no presentation is open',
	slide_out_of_range: 'that slide number is not in the presentation',
	display_trial: 'a display change is waiting for Keep/Revert on the presenter screen',
	busy: 'too many commands at once',
	deckstride_unavailable: 'Deckstride did not answer in time',
	browser_origin_refused: 'request refused',
	unknown_command: 'this Deckstride version does not know the command; update Deckstride',
}

const SWITCH_CHOICES = [
	{ id: 'toggle', label: 'Toggle' },
	{ id: 'on', label: 'On' },
	{ id: 'off', label: 'Off' },
]

const TIMER_CHOICES = [
	{ id: 'toggle', label: 'Start / pause' },
	{ id: 'start', label: 'Start' },
	{ id: 'pause', label: 'Pause' },
	{ id: 'reset', label: 'Reset' },
]

const choice = (value, choices, fallback) => (choices.some((c) => c.id === value) ? value : fallback)

export default class Deckstride extends InstanceBase {
	async init(config) {
		this.setVariableDefinitions(
			Object.fromEntries(
				Object.entries({
					connected: 'Deckstride status available',
					app_version: 'Deckstride version',
					document_name: 'Open document file or folder name',
					document_label: 'Open document name, shortened for a button',
					current_slide: 'Current slide number',
					total_slides: 'Total slides',
					slide_counter: 'Current / total slide display',
					next_slide: 'Next slide number (empty on the last slide)',
					next_slide_label: 'Next slide, e.g. "Slide 5" or "End"',
					displayed_slide: 'Slide confirmed on the audience screens (empty while blank)',
					slide_progress: 'Position in the deck, percent (0–100)',
					blanked: 'Audience screens blanked',
					output_label: 'Audience output: LIVE, BLANK, No screen or No document',
					outputs: 'Number of audience (Slides) screens',
					timer: 'Presenter timer, MM:SS or H:MM:SS (remaining time in countdown mode)',
					timer_title: 'Timer title: Elapsed or Countdown',
					timer_state_label: 'Timer state, e.g. "▶ Running" or "Ⅱ Paused"',
					timer_hh: 'Timer hours, padded for split display',
					timer_mm: 'Timer minutes within hour, padded for split display',
					timer_ss: 'Timer seconds within minute, padded for split display',
					autoplay_label: 'Autoplay On / Off',
					autoplay_seconds: 'Autoplay interval in seconds',
					annotations: 'Arrows/highlights on the current slide',
				}).map(([id, name]) => [id, { name }]),
			),
		)
		this.setFeedbackDefinitions({
			offline: {
				type: 'boolean',
				name: 'Status unavailable',
				options: [],
				defaultStyle: { bgcolor: colors.dark },
				callback: () => !this.state,
			},
			blanked: {
				type: 'boolean',
				name: 'Audience screens blanked',
				options: [],
				defaultStyle: { bgcolor: colors.red, color: colors.white },
				callback: () => this.state?.blanked === true,
			},
			live: {
				type: 'boolean',
				name: 'Audience screens showing slides',
				options: [],
				defaultStyle: { bgcolor: colors.green, color: colors.white },
				callback: () => !!this.state && !this.state.blanked && this.state.displayedSlide != null,
			},
			on_slide: {
				type: 'boolean',
				name: 'Current slide is…',
				options: [{ type: 'number', id: 'slide', label: 'Slide number', default: 1, min: 1, max: 999999 }],
				defaultStyle: { bgcolor: colors.blue, color: colors.white },
				callback: (feedback) =>
					!!this.state?.documentLoaded && this.state.currentSlide === Number(feedback.options.slide),
			},
			first_slide: {
				type: 'boolean',
				name: 'On the first slide',
				options: [],
				defaultStyle: { color: colors.muted },
				callback: () => !!this.state?.documentLoaded && this.state.currentSlide <= 1,
			},
			last_slide: {
				type: 'boolean',
				name: 'On the last slide',
				options: [],
				defaultStyle: { color: colors.muted },
				callback: () =>
					!!this.state?.documentLoaded &&
					this.state.totalSlides > 0 &&
					this.state.currentSlide >= this.state.totalSlides,
			},
			timer_running: {
				type: 'boolean',
				name: 'Timer running',
				options: [],
				defaultStyle: { bgcolor: colors.green, color: colors.white },
				callback: () => this.state?.timerRunning === true,
			},
			timer_paused: {
				type: 'boolean',
				name: 'Timer paused (started, not running)',
				options: [],
				defaultStyle: { bgcolor: colors.amber, color: colors.dark },
				callback: () => !!this.state && !this.state.timerRunning && !this.state.timerWaiting,
			},
			countdown_warning: {
				type: 'boolean',
				name: 'Countdown at or below a time left',
				options: [{ type: 'number', id: 'seconds', label: 'Seconds left', default: 300, min: 0, max: 86400 }],
				defaultStyle: { color: colors.amber },
				callback: (feedback) => countdownBelow(this.state, Number(feedback.options.seconds)),
			},
			countdown_over: {
				type: 'boolean',
				name: 'Countdown reached zero',
				options: [],
				defaultStyle: { bgcolor: colors.red, color: colors.white },
				callback: () => countdownBelow(this.state, 0),
			},
			autoplay: {
				type: 'boolean',
				name: 'Autoplay on',
				options: [],
				defaultStyle: { bgcolor: colors.green, color: colors.white },
				callback: () => this.state?.autoplay === true,
			},
			display_trial: {
				type: 'boolean',
				name: 'Display change waiting for Keep/Revert',
				options: [],
				defaultStyle: { bgcolor: colors.amber, color: colors.dark },
				callback: () => this.state?.displayTrial === true,
			},
			zoomed: {
				type: 'boolean',
				name: 'Page zoomed in',
				options: [],
				defaultStyle: { bgcolor: colors.blue, color: colors.white },
				callback: () => this.state?.zoomed === true,
			},
			annotated: {
				type: 'boolean',
				name: 'Current slide has annotations',
				options: [],
				defaultStyle: { bgcolor: colors.blue, color: colors.white },
				callback: () => (this.state?.annotations ?? 0) > 0,
			},
		})
		this.setActionDefinitions({
			next_slide: {
				name: 'Next slide',
				options: [],
				callback: () => this.control('next', 'next slide'),
			},
			previous_slide: {
				name: 'Previous slide',
				options: [],
				callback: () => this.control('previous', 'previous slide'),
			},
			first_slide: {
				name: 'First slide',
				options: [],
				callback: () => this.control('first', 'first slide'),
			},
			last_slide: {
				name: 'Last slide',
				options: [],
				callback: () => this.control('last', 'last slide'),
			},
			goto_slide: {
				name: 'Go to slide',
				options: [{ type: 'number', id: 'slide', label: 'Slide number', default: 1, min: 1, max: 999999 }],
				callback: (action) => {
					const slide = Number(action.options.slide)
					if (!Number.isInteger(slide) || slide < 1 || slide > 999999) {
						this.log('warn', `go to slide: ${action.options.slide} is not a slide number`)
						return
					}
					return this.control(`goto/${slide}`, `go to slide ${slide}`)
				},
			},
			blank: {
				name: 'Blank audience screens',
				options: [{ type: 'dropdown', id: 'mode', label: 'Blank', default: 'toggle', choices: SWITCH_CHOICES }],
				callback: (action) => {
					const mode = choice(action.options.mode, SWITCH_CHOICES, 'toggle')
					return this.control(`blank/${mode}`, `blank ${mode}`)
				},
			},
			timer: {
				name: 'Presenter timer',
				options: [{ type: 'dropdown', id: 'command', label: 'Command', default: 'toggle', choices: TIMER_CHOICES }],
				callback: (action) => {
					const command = choice(action.options.command, TIMER_CHOICES, 'toggle')
					return this.control(`timer/${command}`, `timer ${command}`)
				},
			},
			autoplay: {
				name: 'Autoplay',
				options: [{ type: 'dropdown', id: 'mode', label: 'Autoplay', default: 'toggle', choices: SWITCH_CHOICES }],
				callback: (action) => {
					const mode = choice(action.options.mode, SWITCH_CHOICES, 'toggle')
					return this.control(`autoplay/${mode}`, `autoplay ${mode}`)
				},
			},
			clear_annotations: {
				name: 'Clear pointer and annotations',
				options: [],
				callback: () => this.control('annotations/clear', 'clear annotations'),
			},
			reset_zoom: {
				name: 'Reset page zoom',
				options: [],
				callback: () => this.control('zoom/reset', 'reset zoom'),
			},
		})
		await this.configUpdated(config)
	}

	baseUrl() {
		const config = this.config ?? {}
		return `http://${config.host || '127.0.0.1'}:${config.port || 18090}`
	}

	async configUpdated(config) {
		this.stopPolling?.()
		this.pollGeneration = (this.pollGeneration ?? 0) + 1
		const generation = this.pollGeneration
		this.config = config
		const interval = Number(config.poll_interval ?? 250)
		if (!Number.isInteger(interval) || interval < 100 || interval > 5000) {
			this.updateStatus(InstanceStatus.BadConfig, 'Polling interval must be between 100 and 5000 milliseconds.')
			this.state = null
			this.setVariableValues(values(null))
			return
		}
		const poll = async () => {
			try {
				const response = await fetch(`${this.baseUrl()}/status`, { signal: AbortSignal.timeout(2000) })
				if (!response.ok) throw new Error(`HTTP ${response.status}`)
				const state = normalize(await response.json())
				if (generation !== this.pollGeneration) return
				this.state = state
				this.updateStatus(InstanceStatus.Ok)
			} catch (error) {
				if (generation !== this.pollGeneration) return
				this.state = null
				this.updateStatus(InstanceStatus.ConnectionFailure, error.message)
			}
			this.setVariableValues(values(this.state))
			this.checkFeedbacks()
		}
		// One poll at a time: the timer and post-command refreshes share this guard.
		const tick = () => {
			if (!this.polling && generation === this.pollGeneration) {
				this.polling = true
				void poll().finally(() => {
					this.polling = false
				})
			}
		}
		this.pollTimer = setInterval(tick, interval)
		this.stopPolling = () => clearInterval(this.pollTimer)
		this.pollNow = tick
		this.updateStatus(InstanceStatus.Connecting)
		await poll()
		const { structure, definitions } = presets(this.label)
		this.setPresetDefinitions(structure, definitions)
	}

	/** Send one command to Deckstride; failures are logged, never thrown. */
	async control(command, description) {
		try {
			const response = await fetch(`${this.baseUrl()}/control/${command}`, {
				method: 'POST',
				signal: AbortSignal.timeout(4000),
			})
			if (!response.ok) {
				const body = await response.json().catch(() => ({}))
				this.log('warn', `${description}: ${CONTROL_REFUSALS[body.error] ?? body.error ?? `HTTP ${response.status}`}`)
			}
		} catch (error) {
			this.log('warn', `${description}: ${error.message}`)
		}
		this.pollNow?.()
	}

	getConfigFields() {
		return [
			{
				type: 'static-text',
				id: 'info',
				width: 12,
				label: 'Deckstride setup',
				value:
					'In Deckstride open Preferences → General → Remote control (Companion) and tick "Allow remote slide control". ' +
					'Tick "Accept other computers on the network" when Companion runs on another computer.',
			},
			{
				type: 'textinput',
				id: 'host',
				label: 'Deckstride computer IP / hostname',
				default: '127.0.0.1',
				width: 8,
				required: true,
			},
			{
				type: 'number',
				id: 'port',
				label: 'Deckstride remote-control port',
				default: 18090,
				min: 1,
				max: 65535,
				width: 4,
				required: true,
			},
			{
				type: 'number',
				id: 'poll_interval',
				label: 'Polling interval (ms)',
				default: 250,
				min: 100,
				max: 5000,
				width: 12,
				required: true,
			},
		]
	}

	async destroy() {
		this.pollGeneration = (this.pollGeneration ?? 0) + 1
		this.stopPolling?.()
	}
}
