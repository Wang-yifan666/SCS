<script lang="ts">
	import { onMount } from 'svelte';
	import type { Profile } from '../../../lib/api/auth';
	import {
		createOffering,
		createPrereq,
		createSlot,
		deleteOffering,
		deletePrereq,
		deleteSlot,
		listCourses,
		listOfferings,
		listPeople,
		listPrereqs,
		listRooms,
		listSlots,
		listTerms,
		updateOffering,
		type Course,
		type Offering,
		type Person,
		type Prereq,
		type Room,
		type Slot,
		type Term
	} from '../../../lib/api/admin';
	import { errorMessage as describeError } from '../../../lib/api/client';
	import { currentTermFor, orderTermsForSelect } from '../../../lib/admin/terms';
	import { STATE_LABELS } from '../../../lib/auth/roles';
	import { loadStaffSession, redirectOnAuthFailure } from '../../../lib/staff/session';
	import StaffShell from '../../../lib/components/StaffShell.svelte';

	const tabs = [
		{ key: 'offerings', label: '教学班' },
		{ key: 'slots', label: '排课节次' },
		{ key: 'prereqs', label: '先修关系' }
	] as const;

	type Section = (typeof tabs)[number]['key'];

	const fieldClass =
		'h-11 w-full rounded-xl border border-line bg-midnight px-3.5 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70';
	const labelClass = 'mb-1.5 block text-xs font-medium text-muted';
	const primaryButtonClass =
		'inline-flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-70';
	const secondaryButtonClass =
		'inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60';
	const rowActionClass =
		'inline-flex h-8 items-center justify-center rounded-lg border border-line px-2.5 text-xs font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60';
	const rowAccentClass =
		'inline-flex h-8 items-center justify-center rounded-lg border border-accent/30 bg-accent/10 px-2.5 text-xs font-medium text-accent transition-colors hover:bg-accent/20 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60';
	const rowDeleteClass =
		'inline-flex h-8 items-center justify-center rounded-lg border border-line px-2.5 text-xs font-medium text-muted transition-colors hover:border-danger/40 hover:text-danger focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60';

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let section = $state<Section>('offerings');
	let notice = $state('');
	let error = $state('');

	let offerings = $state<Offering[]>([]);
	let terms = $state<Term[]>([]);
	let currentTid = $state<string | null>(null);
	let selectedTid = $state('');
	let courses = $state<Course[]>([]);
	let teachers = $state<Person[]>([]);
	let rooms = $state<Room[]>([]);
	let prereqs = $state<Prereq[]>([]);

	// 教学班表单
	let offeringEditing = $state<number | null>(null);
	let offeringOid = $state<number | null>(null);
	let offeringCode = $state('');
	let offeringTid = $state('');
	let offeringSectionNo = $state<number | null>(null);
	let offeringTeacher = $state('');
	let offeringCapacity = $state<number | null>(null);
	let offeringDeadline = $state('');
	let offeringSaving = $state(false);
	let offeringDeleting = $state<number | null>(null);

	// 排课节次
	let selectedOid = $state<number | null>(null);
	let slots = $state<Slot[]>([]);
	let slotsLoading = $state(false);
	let slotsError = $state('');
	let slotDay = $state('');
	let slotPeriod = $state<number | null>(null);
	let slotRid = $state('');
	let slotSaving = $state(false);
	let slotDeleting = $state('');

	// 先修关系
	let prereqCode = $state('');
	let prereqRequired = $state('');
	let prereqSaving = $state(false);
	let prereqDeleting = $state('');

	const orderedTerms = $derived(orderTermsForSelect(terms, currentTid));
	const displayOfferings = $derived(
		selectedTid ? offerings.filter((item) => item.tid === selectedTid) : []
	);
	const selectedOffering = $derived(
		displayOfferings.find((item) => item.oid === selectedOid) ?? null
	);
	const selectedTerm = $derived(terms.find((item) => item.tid === selectedOffering?.tid) ?? null);

	onMount(() => {
		void boot();
	});

	async function boot() {
		bootError = '';
		booting = true;

		try {
			const session = await loadStaffSession('ADM');
			if (!session) return;
			user = session.user;
			token = session.token;
			const [offeringData, termData, courseData, peopleData, roomData, prereqData] =
				await Promise.all([
					listOfferings(token),
					listTerms(token),
					listCourses(token),
					listPeople(token, { kind: 'TEA', page_size: 100 }),
					listRooms(token),
					listPrereqs(token)
				]);
			offerings = offeringData;
			terms = termData;
			currentTid = currentTermFor(termData)?.tid ?? null;
			selectedTid = currentTid ?? orderTermsForSelect(termData, null)[0]?.tid ?? '';
			courses = courseData;
			teachers = peopleData.items;
			rooms = roomData;
			prereqs = prereqData;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载排课数据，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	function courseTitle(code: string): string {
		return courses.find((item) => item.code === code)?.title ?? '—';
	}

	function teacherName(uid: string): string {
		const person = teachers.find((item) => item.uid === uid);
		if (!person) return '—';
		return `${person.full_name}（${STATE_LABELS[person.state]}）`;
	}

	function offeringLabel(offering: Offering): string {
		return `${offering.oid} · ${offering.tid} · ${offering.code} ${courseTitle(offering.code)} · ${offering.section_no} 班 · ${offering.teacher}`;
	}

	function slotKey(slot: Slot): string {
		return `${slot.lesson_day}::${slot.period_no}`;
	}

	async function reloadOfferings() {
		try {
			offerings = await listOfferings(token);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '刷新教学班列表失败，请稍后重试。');
		}
	}

	async function reloadPrereqs() {
		try {
			prereqs = await listPrereqs(token);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '刷新先修关系列表失败，请稍后重试。');
		}
	}

	async function loadSlots(oid: number) {
		slotsLoading = true;
		slotsError = '';
		try {
			slots = await listSlots(token, oid);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			slotsError = describeError(cause, '加载排课节次失败，请稍后重试。');
		} finally {
			slotsLoading = false;
		}
	}

	async function ensureSlotsLoaded() {
		slotsError = '';
		if (displayOfferings.length === 0) {
			selectedOid = null;
			slots = [];
			return;
		}
		if (selectedOid === null || !displayOfferings.some((item) => item.oid === selectedOid)) {
			selectedOid = displayOfferings[0].oid;
		}
		await loadSlots(selectedOid);
	}

	function handleTermFilterChange() {
		notice = '';
		error = '';
		slotDay = '';
		slotPeriod = null;
		slotRid = '';
		if (section !== 'slots') return;
		const list = offerings.filter((item) => item.tid === selectedTid);
		if (list.length === 0) {
			selectedOid = null;
			slots = [];
			return;
		}
		selectedOid = list[0].oid;
		void loadSlots(selectedOid);
	}

	function selectSection(next: Section) {
		if (next === section) return;
		notice = '';
		error = '';
		section = next;
		if (next === 'slots') {
			void ensureSlotsLoaded();
		}
	}

	function closeError() {
		error = '';
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape' && error) closeError();
	}

	function manageSlots(offering: Offering) {
		notice = '';
		error = '';
		slotsError = '';
		slotDay = '';
		slotPeriod = null;
		slotRid = '';
		selectedOid = offering.oid;
		section = 'slots';
		void loadSlots(offering.oid);
	}

	function handleOfferingSelect(event: Event) {
		notice = '';
		error = '';
		slotDay = '';
		slotPeriod = null;
		slotRid = '';
		const raw = (event.currentTarget as HTMLSelectElement).value;
		selectedOid = raw === '' ? null : Number(raw);
		if (selectedOid !== null) void loadSlots(selectedOid);
	}

	// ---------- 教学班 ----------
	function resetOfferingForm() {
		offeringEditing = null;
		offeringOid = null;
		offeringCode = '';
		offeringTid = '';
		offeringSectionNo = null;
		offeringTeacher = '';
		offeringCapacity = null;
		offeringDeadline = '';
	}

	function editOffering(offering: Offering) {
		notice = '';
		error = '';
		offeringEditing = offering.oid;
		offeringOid = offering.oid;
		offeringCode = offering.code;
		offeringTid = offering.tid;
		offeringSectionNo = offering.section_no;
		offeringTeacher = offering.teacher;
		offeringCapacity = offering.capacity;
		offeringDeadline = offering.deadline;
	}

	async function submitOffering(event: SubmitEvent) {
		event.preventDefault();
		if (offeringSaving || offeringDeleting !== null) return;
		notice = '';
		error = '';

		const oid = offeringOid;
		const sectionNo = offeringSectionNo;
		const capacity = offeringCapacity;
		const deadline = offeringDeadline.trim();

		if (offeringEditing === null) {
			if (oid === null || !Number.isInteger(oid) || oid <= 0 || oid > 2147483647) {
				error = '教学班号必须为正整数。';
				return;
			}
		}
		if (!offeringCode) {
			error = '请选择课程。';
			return;
		}
		if (!offeringTid) {
			error = '请选择学期。';
			return;
		}
		if (sectionNo === null || !Number.isInteger(sectionNo) || sectionNo < 1 || sectionNo > 32767) {
			error = '班次必须为 1–32767 的整数。';
			return;
		}
		if (!offeringTeacher) {
			error = '请选择任课教师。';
			return;
		}
		if (
			capacity === null ||
			!Number.isInteger(capacity) ||
			capacity <= 0 ||
			capacity > 2147483647
		) {
			error = '容量必须为正整数。';
			return;
		}
		if (!deadline) {
			error = '请选择录分截止时间。';
			return;
		}
		const deadlineYear = Number(deadline.slice(0, 4));
		if (!Number.isInteger(deadlineYear) || deadlineYear < 2000 || deadlineYear > 2100) {
			error = '录分截止时间年份需在 2000–2100 之间。';
			return;
		}

		offeringSaving = true;
		try {
			if (offeringEditing !== null) {
				const updated = await updateOffering(token, offeringEditing, {
					code: offeringCode,
					tid: offeringTid,
					section_no: sectionNo,
					teacher: offeringTeacher,
					capacity,
					deadline
				});
				selectedTid = updated.tid;
				notice = `已更新教学班 ${updated.oid}。`;
			} else {
				if (oid === null) {
					error = '教学班号必须为正整数。';
					return;
				}
				const created = await createOffering(token, {
					oid,
					code: offeringCode,
					tid: offeringTid,
					section_no: sectionNo,
					teacher: offeringTeacher,
					capacity,
					deadline
				});
				selectedTid = created.tid;
				notice = `已新增教学班 ${created.oid}。`;
			}
			resetOfferingForm();
			await reloadOfferings();
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '保存教学班失败，请稍后重试。');
		} finally {
			offeringSaving = false;
		}
	}

	async function removeOffering(offering: Offering) {
		if (offeringSaving || offeringDeleting !== null) return;
		notice = '';
		error = '';
		if (
			!window.confirm(
				`确定删除教学班 ${offering.oid}（${offering.tid} · ${offering.code} · ${offering.section_no} 班）吗？已有选课或排课时将无法删除。`
			)
		) {
			return;
		}

		offeringDeleting = offering.oid;
		try {
			await deleteOffering(token, offering.oid);
			if (offeringEditing === offering.oid) resetOfferingForm();
			if (selectedOid === offering.oid) {
				selectedOid = null;
				slots = [];
			}
			await reloadOfferings();
			notice = `已删除教学班 ${offering.oid}。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '删除教学班失败，请稍后重试。');
		} finally {
			offeringDeleting = null;
		}
	}

	// ---------- 排课节次 ----------
	async function submitSlot(event: SubmitEvent) {
		event.preventDefault();
		if (selectedOid === null || slotSaving || slotDeleting !== '') return;
		notice = '';
		error = '';

		const day = slotDay.trim();
		const period = slotPeriod;

		if (!day) {
			error = '请选择上课日期。';
			return;
		}
		if (period === null || !Number.isInteger(period) || period < 1 || period > 127) {
			error = '节次必须为 1–127 的整数。';
			return;
		}
		if (!slotRid) {
			error = '请选择教室。';
			return;
		}
		if (selectedTerm && (day < selectedTerm.starts || day > selectedTerm.ends)) {
			error = `上课日期必须在学期 ${selectedTerm.tid} 的 ${selectedTerm.starts} 至 ${selectedTerm.ends} 范围内。`;
			return;
		}
		if (selectedOffering) {
			const room = rooms.find((item) => item.rid === slotRid);
			if (room && room.seats < selectedOffering.capacity) {
				error = `教室 ${room.rid} 仅有 ${room.seats} 个座位，小于教学班容量 ${selectedOffering.capacity}。`;
				return;
			}
		}

		const oid = selectedOid;
		slotSaving = true;
		try {
			const created = await createSlot(token, oid, {
				lesson_day: day,
				period_no: period,
				rid: slotRid
			});
			await loadSlots(oid);
			slotDay = '';
			slotPeriod = null;
			slotRid = '';
			notice = `已添加 ${created.lesson_day} 第 ${created.period_no} 节（${created.rid}）。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '添加排课节次失败，请稍后重试。');
		} finally {
			slotSaving = false;
		}
	}

	async function removeSlot(slot: Slot) {
		if (selectedOid === null || slotSaving || slotDeleting !== '') return;
		notice = '';
		error = '';
		if (!window.confirm(`确定删除 ${slot.lesson_day} 第 ${slot.period_no} 节（${slot.rid}）吗？`)) {
			return;
		}

		const oid = selectedOid;
		slotDeleting = slotKey(slot);
		try {
			await deleteSlot(token, oid, slot.lesson_day, slot.period_no);
			await loadSlots(oid);
			notice = `已删除 ${slot.lesson_day} 第 ${slot.period_no} 节的排课。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '删除排课节次失败，请稍后重试。');
		} finally {
			slotDeleting = '';
		}
	}

	// ---------- 先修关系 ----------
	async function submitPrereq(event: SubmitEvent) {
		event.preventDefault();
		if (prereqSaving || prereqDeleting !== '') return;
		notice = '';
		error = '';

		if (!prereqCode) {
			error = '请选择课程。';
			return;
		}
		if (!prereqRequired) {
			error = '请选择先修课程。';
			return;
		}
		if (prereqCode === prereqRequired) {
			error = '课程与先修课程不能相同。';
			return;
		}

		prereqSaving = true;
		try {
			const created = await createPrereq(token, {
				code: prereqCode,
				required_code: prereqRequired
			});
			await reloadPrereqs();
			prereqRequired = '';
			notice = `已添加先修关系：${created.code} 需先修 ${created.required_code}。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '添加先修关系失败，请稍后重试。');
		} finally {
			prereqSaving = false;
		}
	}

	async function removePrereq(row: Prereq) {
		if (prereqSaving || prereqDeleting !== '') return;
		notice = '';
		error = '';
		if (!window.confirm(`确定删除先修关系：${row.code} 需先修 ${row.required_code} 吗？`)) {
			return;
		}

		prereqDeleting = `${row.code}::${row.required_code}`;
		try {
			await deletePrereq(token, row);
			await reloadPrereqs();
			notice = `已删除先修关系：${row.code} 需先修 ${row.required_code}。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '删除先修关系失败，请稍后重试。');
		} finally {
			prereqDeleting = '';
		}
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<svelte:head>
	<title>排课管理 · SCS Student Course System</title>
	<meta name="description" content="管理员维护教学班、排课节次和课程先修关系。" />
</svelte:head>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载排课管理…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Scheduling</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载排课管理</h1>
			<p role="alert" class="mt-3 text-sm leading-6 text-danger">{bootError}</p>
			<button
				type="button"
				onclick={() => void boot()}
				class="mt-6 inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
			>
				重试
			</button>
		</div>
	</main>
{:else if user}
	<StaffShell {user} active="scheduling">
		<header>
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Scheduling</p>
			<h1 class="mt-2 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
				排课管理
			</h1>
		</header>

		<div class="mt-6 flex flex-wrap items-center justify-between gap-3">
			<div class="flex flex-wrap gap-2" role="tablist" aria-label="排课管理分类">
				{#each tabs as tab (tab.key)}
					<button
						type="button"
						role="tab"
						id={`tab-${tab.key}`}
						aria-selected={section === tab.key}
						aria-controls={`panel-${tab.key}`}
						onclick={() => selectSection(tab.key)}
						class="rounded-xl border px-3.5 py-2 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none {section ===
						tab.key
							? 'border-accent/40 bg-accent/15 text-accent'
							: 'border-line/70 bg-surface text-muted hover:text-foreground'}"
					>
						{tab.label}
					</button>
				{/each}
			</div>
			{#if section !== 'prereqs' && orderedTerms.length > 0}
				<label class="flex items-center gap-2 text-xs text-muted">
					学期
					<select
						aria-label="选择学期"
						bind:value={selectedTid}
						onchange={handleTermFilterChange}
						class="h-10 min-w-36 rounded-xl border border-line/70 bg-midnight px-3 text-sm text-foreground focus:border-accent/50 focus:outline-none"
					>
						{#each orderedTerms as term (term.tid)}
							<option value={term.tid}>
								{term.tid}{term.tid === currentTid ? '（当前学期）' : ''}
							</option>
						{/each}
					</select>
				</label>
			{/if}
		</div>

		{#if notice}
			<div
				role="status"
				class="mt-5 rounded-2xl border border-success/30 bg-success/10 px-4 py-3 text-sm text-success"
			>
				{notice}
			</div>
		{/if}
		{#if section === 'offerings'}
			<div
				id="panel-offerings"
				role="tabpanel"
				aria-labelledby="tab-offerings"
				class="mt-5 grid items-start gap-6 xl:grid-cols-[minmax(340px,400px)_minmax(0,1fr)]"
			>
				<section
					aria-labelledby="offering-form-heading"
					class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<h2 id="offering-form-heading" class="text-base font-semibold text-foreground">
						{offeringEditing !== null ? '编辑教学班' : '新增教学班'}
					</h2>
					<p class="mt-1 text-xs leading-5 text-muted">
						教学班号由管理员指定且创建后不可修改；<br />
						学期和课程在已有选课或排课后不可更换。
					</p>
					<form
						class="mt-5 space-y-4"
						aria-label="教学班表单"
						aria-busy={offeringSaving}
						novalidate
						onsubmit={submitOffering}
					>
						<div class="grid gap-4 sm:grid-cols-2">
							<div>
								<label for="offering-oid" class={labelClass}>教学班号</label>
								<input
									id="offering-oid"
									name="oid"
									type="number"
									min="1"
									step="1"
									inputmode="numeric"
									bind:value={offeringOid}
									disabled={offeringEditing !== null || offeringSaving}
									placeholder="例如 301"
									class={fieldClass}
								/>
							</div>
							<div>
								<label for="offering-section" class={labelClass}>班次</label>
								<input
									id="offering-section"
									name="section_no"
									type="number"
									min="1"
									max="32767"
									step="1"
									inputmode="numeric"
									bind:value={offeringSectionNo}
									disabled={offeringSaving}
									placeholder="例如 1"
									class={fieldClass}
								/>
							</div>
						</div>
						<div>
							<label for="offering-code" class={labelClass}>课程</label>
							<select
								id="offering-code"
								name="code"
								bind:value={offeringCode}
								disabled={offeringSaving}
								class={fieldClass}
							>
								<option value="">请选择课程</option>
								{#each courses as course (course.code)}
									<option value={course.code}>{course.code} · {course.title}</option>
								{/each}
							</select>
							{#if courses.length === 0}
								<p class="mt-1.5 text-[11px] leading-5 text-muted">
									当前没有课程，请先在“基础数据 → 课程”中新增。
								</p>
							{/if}
						</div>
						<div>
							<label for="offering-tid" class={labelClass}>学期</label>
							<select
								id="offering-tid"
								name="tid"
								bind:value={offeringTid}
								disabled={offeringSaving}
								class={fieldClass}
							>
								<option value="">请选择学期</option>
								{#each terms as term (term.tid)}
									<option value={term.tid}>
										{term.tid} · {term.starts} 至 {term.ends}
									</option>
								{/each}
							</select>
							{#if terms.length === 0}
								<p class="mt-1.5 text-[11px] leading-5 text-muted">
									当前没有学期，请先在“基础数据 → 学期”中新增。
								</p>
							{/if}
						</div>
						<div>
							<label for="offering-teacher" class={labelClass}>任课教师</label>
							<select
								id="offering-teacher"
								name="teacher"
								bind:value={offeringTeacher}
								disabled={offeringSaving}
								class={fieldClass}
							>
								<option value="">请选择任课教师</option>
								{#each teachers as teacher (teacher.uid)}
									<option value={teacher.uid}>
										{teacher.uid} · {teacher.full_name}{teacher.state === 'ACTIVE'
											? ''
											: `（${STATE_LABELS[teacher.state]}）`}
									</option>
								{/each}
							</select>
						</div>
						<div class="grid gap-4 sm:grid-cols-2">
							<div>
								<label for="offering-capacity" class={labelClass}>容量</label>
								<input
									id="offering-capacity"
									name="capacity"
									type="number"
									min="1"
									step="1"
									inputmode="numeric"
									bind:value={offeringCapacity}
									disabled={offeringSaving}
									placeholder="例如 30"
									class={fieldClass}
								/>
							</div>
							<div>
								<label for="offering-deadline" class={labelClass}>录分截止时间</label>
								<input
									id="offering-deadline"
									name="deadline"
									type="datetime-local"
									step="1"
									min="2000-01-01T00:00"
									max="2100-12-31T23:59"
									bind:value={offeringDeadline}
									disabled={offeringSaving}
									class={fieldClass}
								/>
							</div>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							<button type="submit" disabled={offeringSaving} class="{primaryButtonClass} flex-1">
								{#if offeringSaving}
									<span
										class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
										aria-hidden="true"
									></span>
									正在保存…
								{:else}
									{offeringEditing !== null ? '保存修改' : '新增教学班'}
								{/if}
							</button>
							{#if offeringEditing !== null}
								<button
									type="button"
									onclick={resetOfferingForm}
									disabled={offeringSaving}
									class={secondaryButtonClass}
								>
									取消编辑
								</button>
							{/if}
						</div>
					</form>
				</section>

				<section
					aria-labelledby="offering-list-heading"
					class="min-w-0 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<h2 id="offering-list-heading" class="text-base font-semibold text-foreground">
							教学班列表
						</h2>
						<p class="text-xs text-muted">共 {displayOfferings.length} 个教学班</p>
					</div>
					{#if displayOfferings.length === 0}
						<p
							class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							{offerings.length === 0 ? '暂无教学班数据。' : '该学期暂无教学班数据。'}
						</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[900px] text-left text-sm">
								<caption class="sr-only">教学班列表，包含节次管理、编辑和删除操作</caption>
								<thead class="text-[11px] tracking-wide text-muted uppercase">
									<tr>
										<th scope="col" class="pr-4 pb-2 font-medium">教学班号</th>
										<th scope="col" class="pr-4 pb-2 font-medium">学期</th>
										<th scope="col" class="pr-4 pb-2 font-medium">课程</th>
										<th scope="col" class="pr-4 pb-2 font-medium">班次</th>
										<th scope="col" class="pr-4 pb-2 font-medium">任课教师</th>
										<th scope="col" class="pr-4 pb-2 font-medium">容量</th>
										<th scope="col" class="pr-4 pb-2 font-medium">录分截止</th>
										<th scope="col" class="pb-2 font-medium">操作</th>
									</tr>
								</thead>
								<tbody>
									{#each displayOfferings as offering (offering.oid)}
										<tr class="border-t border-line/60">
											<td class="py-3 pr-4 font-mono text-xs text-foreground">{offering.oid}</td>
											<td class="py-3 pr-4 font-mono text-xs text-foreground">{offering.tid}</td>
											<td class="py-3 pr-4">
												<span class="font-mono text-xs text-foreground">{offering.code}</span>
												<span class="block text-[11px] text-muted">
													{courseTitle(offering.code)}
												</span>
											</td>
											<td class="py-3 pr-4 text-foreground">{offering.section_no} 班</td>
											<td class="py-3 pr-4">
												<span class="font-mono text-xs text-foreground">{offering.teacher}</span>
												<span class="block text-[11px] text-muted">
													{teacherName(offering.teacher)}
												</span>
											</td>
											<td class="py-3 pr-4 text-foreground">{offering.capacity}</td>
											<td class="py-3 pr-4 text-xs text-muted">
												{offering.deadline.replace('T', ' ')}
											</td>
											<td class="py-3">
												<div class="flex flex-wrap items-center gap-2">
													<button
														type="button"
														onclick={() => manageSlots(offering)}
														disabled={offeringSaving || offeringDeleting !== null}
														class={rowAccentClass}
													>
														管理节次
													</button>
													<button
														type="button"
														onclick={() => editOffering(offering)}
														disabled={offeringSaving || offeringDeleting !== null}
														class={rowActionClass}
													>
														编辑
													</button>
													<button
														type="button"
														onclick={() => void removeOffering(offering)}
														disabled={offeringSaving || offeringDeleting !== null}
														class={rowDeleteClass}
													>
														{offeringDeleting === offering.oid ? '删除中…' : '删除'}
													</button>
												</div>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			</div>
		{:else if section === 'slots'}
			<div
				id="panel-slots"
				role="tabpanel"
				aria-labelledby="tab-slots"
				class="mt-5 grid items-start gap-6 xl:grid-cols-[minmax(340px,400px)_minmax(0,1fr)]"
			>
				<section
					aria-labelledby="slot-form-heading"
					class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<h2 id="slot-form-heading" class="text-base font-semibold text-foreground">排课节次</h2>
					<p class="mt-1 text-xs leading-5 text-muted">
						选择教学班后添加或删除节次。教室座位数不得少于教学班容量。
					</p>

					{#if displayOfferings.length === 0}
						<p
							class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							{offerings.length === 0
								? '暂无教学班，请先在“教学班”标签页创建。'
								: '该学期暂无教学班，请切换学期或先在“教学班”标签页创建。'}
						</p>
					{:else}
						<div class="mt-5">
							<label for="slot-offering" class={labelClass}>选择教学班</label>
							<select
								id="slot-offering"
								name="offering"
								bind:value={selectedOid}
								onchange={handleOfferingSelect}
								class={fieldClass}
							>
								{#each displayOfferings as offering (offering.oid)}
									<option value={offering.oid}>{offeringLabel(offering)}</option>
								{/each}
							</select>
						</div>

						{#if selectedOffering}
							<div
								class="mt-4 space-y-1 rounded-2xl border border-line/60 bg-midnight/30 p-3.5 text-xs leading-6 text-muted"
							>
								<p>
									学期：<span class="font-mono text-foreground">{selectedOffering.tid}</span>
									{#if selectedTerm}
										（{selectedTerm.starts} 至 {selectedTerm.ends}）
									{/if}
								</p>
								<p>
									课程：<span class="text-foreground">
										{selectedOffering.code} · {courseTitle(selectedOffering.code)}
									</span>
									· {selectedOffering.section_no} 班
								</p>
								<p>
									任课教师：<span class="text-foreground">
										{selectedOffering.teacher} · {teacherName(selectedOffering.teacher)}
									</span>
								</p>
								<p>容量：<span class="text-foreground">{selectedOffering.capacity}</span> 人</p>
							</div>

							<form
								class="mt-5 space-y-4"
								aria-label="排课节次表单"
								aria-busy={slotSaving}
								novalidate
								onsubmit={submitSlot}
							>
								<div class="grid gap-4 sm:grid-cols-2">
									<div>
										<label for="slot-day" class={labelClass}>上课日期</label>
										<input
											id="slot-day"
											name="lesson_day"
											type="date"
											min={selectedTerm?.starts ?? undefined}
											max={selectedTerm?.ends ?? undefined}
											bind:value={slotDay}
											disabled={slotSaving}
											class={fieldClass}
										/>
									</div>
									<div>
										<label for="slot-period" class={labelClass}>节次</label>
										<input
											id="slot-period"
											name="period_no"
											type="number"
											min="1"
											max="127"
											step="1"
											inputmode="numeric"
											bind:value={slotPeriod}
											disabled={slotSaving}
											placeholder="例如 1"
											class={fieldClass}
										/>
									</div>
								</div>
								<div>
									<label for="slot-rid" class={labelClass}>教室</label>
									<select
										id="slot-rid"
										name="rid"
										bind:value={slotRid}
										disabled={slotSaving}
										class={fieldClass}
									>
										<option value="">请选择教室</option>
										{#each rooms as room (room.rid)}
											<option value={room.rid}>{room.rid} · {room.seats} 座</option>
										{/each}
									</select>
									{#if rooms.length === 0}
										<p class="mt-1.5 text-[11px] leading-5 text-muted">
											当前没有教室，请先在“基础数据 → 教室”中新增。
										</p>
									{/if}
								</div>
								<button type="submit" disabled={slotSaving} class={primaryButtonClass}>
									{#if slotSaving}
										<span
											class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
											aria-hidden="true"
										></span>
										正在添加…
									{:else}
										添加节次
									{/if}
								</button>
							</form>
						{/if}
					{/if}
				</section>

				<section
					aria-labelledby="slot-list-heading"
					class="min-w-0 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<h2 id="slot-list-heading" class="text-base font-semibold text-foreground">节次列表</h2>
						<p class="text-xs text-muted">
							{#if selectedOffering}
								教学班 {selectedOffering.oid} · 共 {slots.length} 节
							{:else}
								请先选择教学班
							{/if}
						</p>
					</div>

					{#if selectedOid === null}
						<p class="mt-5 text-sm text-muted">选择教学班后查看已排节次。</p>
					{:else if slotsLoading}
						<p role="status" class="mt-5 flex items-center gap-2 text-sm text-muted">
							<span
								class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
								aria-hidden="true"
							></span>
							正在加载排课节次…
						</p>
					{:else if slotsError}
						<div class="mt-5 rounded-2xl border border-danger/30 bg-danger/10 p-4">
							<p role="alert" class="text-sm leading-6 text-danger">{slotsError}</p>
							<button
								type="button"
								onclick={() => selectedOid !== null && void loadSlots(selectedOid)}
								class="mt-3 inline-flex h-9 items-center justify-center rounded-lg border border-line px-3 text-xs font-medium text-foreground transition-colors hover:border-accent/40 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
							>
								重试
							</button>
						</div>
					{:else if slots.length === 0}
						<p
							class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							该教学班还没有排课节次。
						</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[480px] text-left text-sm">
								<caption class="sr-only">当前教学班排课节次列表，包含删除操作</caption>
								<thead class="text-[11px] tracking-wide text-muted uppercase">
									<tr>
										<th scope="col" class="pr-4 pb-2 font-medium">上课日期</th>
										<th scope="col" class="pr-4 pb-2 font-medium">节次</th>
										<th scope="col" class="pr-4 pb-2 font-medium">教室</th>
										<th scope="col" class="pb-2 font-medium">操作</th>
									</tr>
								</thead>
								<tbody>
									{#each slots as slot (slotKey(slot))}
										<tr class="border-t border-line/60">
											<td class="py-3 pr-4 font-mono text-xs text-foreground">
												{slot.lesson_day}
											</td>
											<td class="py-3 pr-4 text-foreground">第 {slot.period_no} 节</td>
											<td class="py-3 pr-4">
												<span class="font-mono text-xs text-foreground">{slot.rid}</span>
												<span class="block text-[11px] text-muted">
													{rooms.find((room) => room.rid === slot.rid)?.seats ?? '—'} 座
												</span>
											</td>
											<td class="py-3">
												<button
													type="button"
													onclick={() => void removeSlot(slot)}
													disabled={slotSaving || slotDeleting !== ''}
													class={rowDeleteClass}
												>
													{slotDeleting === slotKey(slot) ? '删除中…' : '删除'}
												</button>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			</div>
		{:else}
			<div
				id="panel-prereqs"
				role="tabpanel"
				aria-labelledby="tab-prereqs"
				class="mt-5 grid items-start gap-6 xl:grid-cols-[minmax(340px,400px)_minmax(0,1fr)]"
			>
				<section
					aria-labelledby="prereq-form-heading"
					class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<h2 id="prereq-form-heading" class="text-base font-semibold text-foreground">
						添加先修关系
					</h2>
					<p class="mt-1 text-xs leading-5 text-muted">
						课程与先修课程必须不同且都已存在；重复关系会被后端拒绝。当前不支持修改已有关系。
					</p>
					<form
						class="mt-5 space-y-4"
						aria-label="先修关系表单"
						aria-busy={prereqSaving}
						novalidate
						onsubmit={submitPrereq}
					>
						<div>
							<label for="prereq-code" class={labelClass}>课程</label>
							<select
								id="prereq-code"
								name="code"
								bind:value={prereqCode}
								disabled={prereqSaving}
								class={fieldClass}
							>
								<option value="">请选择课程</option>
								{#each courses as course (course.code)}
									<option value={course.code}>{course.code} · {course.title}</option>
								{/each}
							</select>
						</div>
						<div>
							<label for="prereq-required" class={labelClass}>先修课程</label>
							<select
								id="prereq-required"
								name="required_code"
								bind:value={prereqRequired}
								disabled={prereqSaving}
								class={fieldClass}
							>
								<option value="">请选择先修课程</option>
								{#each courses as course (course.code)}
									<option value={course.code}>{course.code} · {course.title}</option>
								{/each}
							</select>
							{#if courses.length === 0}
								<p class="mt-1.5 text-[11px] leading-5 text-muted">
									当前没有课程，请先在“基础数据 → 课程”中新增。
								</p>
							{/if}
						</div>
						<button type="submit" disabled={prereqSaving} class={primaryButtonClass}>
							{#if prereqSaving}
								<span
									class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
									aria-hidden="true"
								></span>
								正在添加…
							{:else}
								添加先修关系
							{/if}
						</button>
					</form>
				</section>

				<section
					aria-labelledby="prereq-list-heading"
					class="min-w-0 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<h2 id="prereq-list-heading" class="text-base font-semibold text-foreground">
							先修关系列表
						</h2>
						<p class="text-xs text-muted">共 {prereqs.length} 条先修关系</p>
					</div>
					{#if prereqs.length === 0}
						<p
							class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							暂无先修关系。
						</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[560px] text-left text-sm">
								<caption class="sr-only">先修关系列表，包含删除操作</caption>
								<thead class="text-[11px] tracking-wide text-muted uppercase">
									<tr>
										<th scope="col" class="pr-4 pb-2 font-medium">课程</th>
										<th scope="col" class="pr-4 pb-2 font-medium">先修课程</th>
										<th scope="col" class="pb-2 font-medium">操作</th>
									</tr>
								</thead>
								<tbody>
									{#each prereqs as row (`${row.code}::${row.required_code}`)}
										<tr class="border-t border-line/60">
											<td class="py-3 pr-4">
												<span class="font-mono text-xs text-foreground">{row.code}</span>
												<span class="block text-[11px] text-muted">{courseTitle(row.code)}</span>
											</td>
											<td class="py-3 pr-4">
												<span class="font-mono text-xs text-foreground">
													{row.required_code}
												</span>
												<span class="block text-[11px] text-muted">
													{courseTitle(row.required_code)}
												</span>
											</td>
											<td class="py-3">
												<button
													type="button"
													onclick={() => void removePrereq(row)}
													disabled={prereqSaving || prereqDeleting !== ''}
													class={rowDeleteClass}
												>
													{prereqDeleting === `${row.code}::${row.required_code}`
														? '删除中…'
														: '删除'}
												</button>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			</div>
		{/if}

		{#if error}
			<div class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4">
				<div
					role="alertdialog"
					aria-modal="true"
					aria-labelledby="scheduling-error-title"
					aria-describedby="scheduling-error-message"
					class="w-full max-w-md rounded-3xl border border-danger/40 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<h2 id="scheduling-error-title" class="text-lg font-semibold text-foreground">
						操作失败
					</h2>
					<p id="scheduling-error-message" role="alert" class="mt-3 text-sm leading-6 text-danger">
						{error}
					</p>
					<div class="mt-5 flex justify-end">
						<button
							type="button"
							onclick={closeError}
							class="inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
						>
							关闭
						</button>
					</div>
				</div>
			</div>
		{/if}
	</StaffShell>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="text-sm">正在跳转…</p>
	</main>
{/if}
