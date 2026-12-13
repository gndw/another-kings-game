import "./CartIcon.css";

interface CartIconProps {
  /** Whether it carries goods. */
  isLoaded: boolean;
}

/** A small cart heading right, centred on the origin, for the SVG map. */
const CartIcon = ({ isLoaded }: CartIconProps) => {
  return (
    <g className="cart-icon">
      {isLoaded && <path d="M-5.5,-1.5Q-1.2,-8.5 3,-1.5Z" className="cart-icon-goods" />}
      <path d="M-6.5,-1.5H4L3,2H-5.5Z" className="cart-icon-box" />
      <path d="M3.5,0L8,1" className="cart-icon-shaft" />
      <circle cx={-1.2} cy={2.6} r={2} className="cart-icon-wheel" />
    </g>
  );
};

export default CartIcon;
