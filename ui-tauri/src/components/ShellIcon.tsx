import React, { useEffect, useState } from 'react';
import { shellThumbUrl } from '../types';

export const WinFolderSvg: React.FC<{ size?: number }> = ({ size = 18 }) => (
  <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
    <path
      d="M2 6C2 4.895 2.895 4 4 4H9.172C9.702 4 10.211 4.211 10.586 4.586L12 6H20C21.105 6 22 6.895 22 8V18C22 19.105 21.105 20 20 20H4C2.895 20 2 19.105 2 18V6Z"
      fill="#F5C042"
    />
    <path
      d="M2 8.5H22V18C22 19.105 21.105 20 20 20H4C2.895 20 2 19.105 2 18V8.5Z"
      fill="#FAD568"
    />
  </svg>
);

export const WinHomeSvg: React.FC<{ size?: number }> = ({ size = 16 }) => (
  <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
    <path
      d="M12 3L3 10.5V20C3 20.552 3.448 21 4 21H9.5V15H14.5V21H20C20.552 21 21 20.552 21 20V10.5L12 3Z"
      fill="#E67E22"
    />
  </svg>
);

export const ShellIcon: React.FC<{
  path: string;
  size: number;
  isDir: boolean;
  className?: string;
}> = ({ path, size, isDir, className }) => {
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    setFailed(false);
  }, [path]);
  if (failed || !path) {
    return isDir ? <WinFolderSvg size={size} /> : (
      <svg width={size} height={size} viewBox="0 0 24 24" fill="none">
        <path d="M6 2H14L19 7V20C19 21.1 18.1 22 17 22H6C4.9 22 4 21.1 4 20V4C4 2.9 4.9 2 6 2Z" fill="#E9ECF2" stroke="#9AA0AC" strokeWidth="1.2" />
      </svg>
    );
  }
  const reqSize = size >= 40 ? 128 : 32;
  return (
    <img
      src={shellThumbUrl(path, reqSize, isDir)}
      width={size}
      height={size}
      draggable={false}
      alt=""
      className={className}
      style={{ objectFit: 'contain', display: 'block', flexShrink: 0 }}
      onError={() => setFailed(true)}
    />
  );
};
