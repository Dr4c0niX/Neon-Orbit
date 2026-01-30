export default function Button({ children, onClick, type = "button", variant = "primary" }) {
  const baseClasses = "group relative w-full px-8 py-4 rounded-lg overflow-hidden transition-all font-bold tracking-widest uppercase";
  
  const variants = {
    primary: "bg-cyan-500/10 border border-cyan-500/50 hover:bg-cyan-500/20",
    secondary: "bg-white/5 border border-white/10 backdrop-blur-md hover:bg-white/10"
  };

  return (
    <button
      type={type}
      onClick={onClick}
      className={`${baseClasses} ${variants[variant]}`}
    >
      <span className="relative z-10">{children}</span>
      <div className={`absolute inset-0 ${variant === 'primary' ? 'bg-cyan-500' : 'bg-white'} mix-blend-overlay opacity-0 group-hover:opacity-20 transition-opacity`}></div>
    </button>
  );
}