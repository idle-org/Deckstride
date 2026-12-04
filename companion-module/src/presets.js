/**
 * Preset definitions. Titled displays are offered as a layered preset (small title
 * over a large value, optional native gauge) with a simple-text fallback for hosts
 * that cannot render layered buttons.
 *
 * Layered geometry is in percent of the button; text `fontsize` is a percent of its
 * own element's height.
 */
export const colors = {
	dark: 0x17212b,
	green: 0x159447,
	red: 0xba2936,
	amber: 0xe09b20,
	blue: 0x286ba8,
	navigation: 0x243b50,
	white: 0xffffff,
	title: 0xb8c2cc,
	muted: 0x889099,
}

const offlineSimple = (text) => ({
	feedbackId: 'offline',
	options: {},
	style: { text, bgcolor: colors.dark, color: colors.muted },
})

/** Plain text button, also used as the fallback variant. */
function simple(name, text, bgcolor, { feedbacks = [], actions = [] } = {}) {
	return {
		type: 'simple',
		name,
		style: { text, size: 'auto', color: colors.white, bgcolor, show_topbar: true },
		steps: [{ down: actions, up: [] }],
		feedbacks: [...feedbacks, offlineSimple(`${name}\nOFFLINE`)],
	}
}

const override = (elementId, elementProperty, value) => ({ elementId, elementProperty, override: value })

/**
 * A display with a small title line above a large value.
 * `highlights`: boolean feedbacks that recolour the background and text.
 * `valueColors`: boolean feedbacks that recolour only the value.
 * `gauge`: variable expression (0–100) drawn as a bar along the bottom edge.
 * `actions`: pressing the button sends these actions.
 */
export function titled(
	name,
	title,
	value,
	bgcolor,
	{ highlights = [], valueColors = [], gauge = null, actions = [] } = {},
) {
	const elements = [
		{ id: 'background', type: 'box', x: 0, y: 0, width: 100, height: 100, color: bgcolor },
		{
			id: 'title',
			type: 'text',
			x: 3,
			y: 13,
			width: 94,
			height: 30,
			text: title,
			fontsize: 92,
			fontsizeAllowShrink: true,
			color: colors.title,
			halign: 'center',
			valign: 'center',
		},
		{
			id: 'value',
			type: 'text',
			x: 3,
			y: 43,
			width: 94,
			height: gauge ? 47 : 52,
			text: value,
			fontsize: 62,
			fontsizeAllowShrink: true,
			weight: 'bold',
			color: colors.white,
			halign: 'center',
			valign: 'center',
		},
	]
	if (gauge) {
		elements.push({
			id: 'gauge',
			type: 'gauge',
			x: 0,
			y: 90,
			width: 100,
			height: 10,
			value: { isExpression: true, value: gauge },
			min: 0,
			max: 100,
			orientation: 'horizontal',
			stops: [{ value: 0, color: colors.blue, gradient: false }],
			trackStyle: 'dimmed',
		})
	}
	const highlightFeedbacks = (layered) =>
		highlights.map(({ feedbackId, options = {}, bgcolor: fill, color }) =>
			layered
				? {
						feedbackId,
						options,
						styleOverrides: [
							override('background', 'color', fill),
							override('title', 'color', color),
							override('value', 'color', color),
						],
					}
				: { feedbackId, options, style: { bgcolor: fill, color } },
		)
	const valueFeedbacks = (layered) =>
		valueColors.map(({ feedbackId, options = {}, color }) =>
			layered
				? { feedbackId, options, styleOverrides: [override('value', 'color', color)] }
				: { feedbackId, options, style: { color } },
		)
	return {
		type: 'alternatives',
		variants: [
			{
				type: 'layered',
				name,
				elements,
				feedbacks: [
					...highlightFeedbacks(true),
					...valueFeedbacks(true),
					{
						feedbackId: 'offline',
						options: {},
						styleOverrides: [
							override('background', 'color', colors.dark),
							override('value', 'text', 'OFFLINE'),
							override('value', 'color', colors.muted),
						],
					},
				],
				steps: [{ down: actions, up: [] }],
			},
			simple(name, `${title}\n${value}`, bgcolor, {
				feedbacks: [...highlightFeedbacks(false), ...valueFeedbacks(false)],
				actions,
			}),
		],
	}
}

/** Control button: label above its symbol. */
export function control(name, text, actionId, options = {}, { bgcolor = colors.navigation, feedbacks = [] } = {}) {
	return {
		type: 'simple',
		name,
		style: { text, size: '18', color: colors.white, bgcolor, show_topbar: true },
		steps: [{ down: [{ actionId, options }], up: [] }],
		feedbacks: [...feedbacks, offlineSimple(`${text}\nOFFLINE`)],
	}
}

export function presets(label) {
	const v = (id) => `$(${label}:${id})`
	const blanked = { feedbackId: 'blanked', bgcolor: colors.red, color: colors.white }
	const live = { feedbackId: 'live', bgcolor: colors.green, color: colors.white }
	const running = { feedbackId: 'timer_running', bgcolor: colors.green, color: colors.white }
	const paused = { feedbackId: 'timer_paused', bgcolor: colors.amber, color: colors.dark }
	const atEdge = (feedbackId) => ({ feedbackId, options: {}, style: { color: colors.muted } })
	const definitions = {
		document: simple('Document name', v('document_label'), colors.dark),
		slide_counter: titled('Current / total slides', 'Slide', v('slide_counter'), colors.blue, {
			gauge: v('slide_progress'),
		}),
		current_slide: simple('Current slide', v('current_slide'), colors.blue),
		total_slides: simple('Total slides', v('total_slides'), colors.dark),
		next_slide: titled('Next slide', 'Next', v('next_slide_label'), colors.dark),

		first_slide: control('First slide', 'FIRST\n|◀', 'first_slide', {}, { feedbacks: [atEdge('first_slide')] }),
		previous_slide: control('Previous slide', 'PREV\n◀', 'previous_slide', {}, { feedbacks: [atEdge('first_slide')] }),
		next_slide_control: control('Next slide', 'NEXT\n▶', 'next_slide', {}, { feedbacks: [atEdge('last_slide')] }),
		last_slide: control('Last slide', 'LAST\n▶|', 'last_slide', {}, { feedbacks: [atEdge('last_slide')] }),
		goto_slide: control(
			'Go to slide 1 (edit the action to choose the slide)',
			'GO TO\n1',
			'goto_slide',
			{ slide: 1 },
			{ feedbacks: [{ feedbackId: 'on_slide', options: { slide: 1 }, style: { bgcolor: colors.blue } }] },
		),

		blank_toggle: titled('Blank toggle — red while blank, green while live', 'Output', v('output_label'), colors.dark, {
			highlights: [blanked, live],
			actions: [{ actionId: 'blank', options: { mode: 'toggle' } }],
		}),
		blank_on: control(
			'Blank on',
			'BLANK\n■',
			'blank',
			{ mode: 'on' },
			{
				bgcolor: colors.dark,
				feedbacks: [{ feedbackId: 'blanked', options: {}, style: { bgcolor: colors.red } }],
			},
		),
		blank_off: control(
			'Show slides (blank off)',
			'SHOW\n▣',
			'blank',
			{ mode: 'off' },
			{
				bgcolor: colors.dark,
				feedbacks: [{ feedbackId: 'live', options: {}, style: { bgcolor: colors.green } }],
			},
		),

		timer: titled('Timer — press to start/pause', v('timer_title'), v('timer'), colors.dark, {
			highlights: [running, paused],
			valueColors: [
				{ feedbackId: 'countdown_warning', options: { seconds: 300 }, color: colors.amber },
				{ feedbackId: 'countdown_over', color: colors.red },
			],
			actions: [{ actionId: 'timer', options: { command: 'toggle' } }],
		}),
		timer_state: titled('Timer state', 'Timer', v('timer_state_label'), colors.dark, {
			highlights: [running, paused],
		}),
		timer_reset: control('Reset timer', 'TIMER\nRESET', 'timer', { command: 'reset' }, { bgcolor: colors.dark }),

		autoplay: titled('Autoplay toggle', 'Autoplay', v('autoplay_label'), colors.dark, {
			highlights: [{ feedbackId: 'autoplay', bgcolor: colors.green, color: colors.white }],
			actions: [{ actionId: 'autoplay', options: { mode: 'toggle' } }],
		}),
		clear_annotations: control(
			'Clear pointer and annotations',
			'CLEAR\nMARKS',
			'clear_annotations',
			{},
			{
				bgcolor: colors.dark,
				feedbacks: [{ feedbackId: 'annotated', options: {}, style: { bgcolor: colors.blue } }],
			},
		),
		reset_zoom: control(
			'Reset page zoom',
			'ZOOM\nFIT',
			'reset_zoom',
			{},
			{
				bgcolor: colors.dark,
				feedbacks: [{ feedbackId: 'zoomed', options: {}, style: { bgcolor: colors.blue } }],
			},
		),

		...Object.fromEntries(
			['hh', 'mm', 'ss'].map((part, index) => [
				`timer_${part}`,
				{
					type: 'simple',
					name: `Timer ${part.toUpperCase()} (${index + 1}/3)`,
					style: {
						text: v(`timer_${part}`),
						size: 'auto',
						color: colors.white,
						bgcolor: colors.dark,
						show_topbar: true,
						alignment: 'center:center',
					},
					steps: [{ down: [], up: [] }],
					feedbacks: [
						{ feedbackId: 'countdown_warning', options: { seconds: 300 }, style: { color: colors.amber } },
						{ feedbackId: 'countdown_over', options: {}, style: { color: colors.red } },
						offlineSimple('--'),
					],
				},
			]),
		),
	}
	const structure = [
		{
			id: 'slides',
			name: 'Slides',
			definitions: ['document', 'slide_counter', 'current_slide', 'total_slides', 'next_slide'],
		},
		{
			id: 'control',
			name: 'Slide control',
			definitions: ['first_slide', 'previous_slide', 'next_slide_control', 'last_slide', 'goto_slide'],
		},
		{
			id: 'output',
			name: 'Blank',
			definitions: ['blank_toggle', 'blank_on', 'blank_off'],
		},
		{
			id: 'timer',
			name: 'Timer',
			definitions: ['timer', 'timer_state', 'timer_reset'],
		},
		{
			id: 'tools',
			name: 'Autoplay and tools',
			definitions: ['autoplay', 'clear_annotations', 'reset_zoom'],
		},
		{
			id: 'timer_digits',
			name: 'Timer — large HH / MM / SS',
			definitions: ['timer_hh', 'timer_mm', 'timer_ss'],
		},
	]
	return { structure, definitions }
}
