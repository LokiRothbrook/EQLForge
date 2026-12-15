/** A small bug, for "report a problem" (same stroke style as CoffeeIcon). */
export default function BugIcon({ size = 15 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M8 9a4 4 0 0 1 8 0v5a4 4 0 0 1-8 0V9Z" />
      <path d="M9.5 5.5 8 3.5M14.5 5.5 16 3.5" />
      <path d="M12 9v9" />
      <path d="M8 11H4.5M8 15H4M16 11h3.5M16 15h4M8.5 18.5 6 20.5M15.5 18.5 18 20.5" />
    </svg>
  );
}
