interface Props {
  label?: string
  onClick(): void
}

export default function BackButton({ label = 'Back', onClick }: Props) {
  return (
    <button type="button" className="btn btn-ghost back-btn" onClick={onClick}>
      ← {label}
    </button>
  )
}
