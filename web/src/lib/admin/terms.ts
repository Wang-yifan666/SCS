import type { Term } from '../api/admin';

function localISODate(date: Date): string {
	const year = date.getFullYear();
	const month = String(date.getMonth() + 1).padStart(2, '0');
	const day = String(date.getDate()).padStart(2, '0');
	return `${year}-${month}-${day}`;
}

/** 与后端 v_current_term 的规则一致：取当前日期落在起止日期内、starts 最新的一条学期。 */
export function currentTermFor(terms: Term[], now: Date = new Date()): Term | null {
	const today = localISODate(now);
	return (
		terms
			.filter((term) => term.starts <= today && today <= term.ends)
			.sort((a, b) => b.starts.localeCompare(a.starts))[0] ?? null
	);
}

/** 当前学期排在最前，其余学期按开始日期倒序，便于下拉列表选择。 */
export function orderTermsForSelect(terms: Term[], currentTid: string | null): Term[] {
	return [...terms].sort(
		(a, b) =>
			Number(b.tid === currentTid) - Number(a.tid === currentTid) ||
			b.starts.localeCompare(a.starts) ||
			a.tid.localeCompare(b.tid)
	);
}
