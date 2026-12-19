import { describe, expect, it } from 'vitest';
import {
  decryptAesGcmContainer,
  diagnoseFileHeader,
  encryptAesGcmContainer,
  isFfencWebContainer
} from './archive_repair';

describe('archive_repair', () => {
  it('encrypts and decrypts FFW1 AES-256-GCM vault containers and rejects wrong passphrases', async () => {
    const plain = new TextEncoder().encode('FileFusion zero-upload vault payload');
    const encrypted = await encryptAesGcmContainer(plain, 'correct horse battery staple');
    expect(isFfencWebContainer(encrypted)).toBe(true);
    expect(diagnoseFileHeader('secret.ffenc', encrypted).recoverabilityGrade).toBe('A');

    const decrypted = await decryptAesGcmContainer(encrypted, 'correct horse battery staple');
    expect(new TextDecoder().decode(decrypted)).toBe('FileFusion zero-upload vault payload');

    await expect(decryptAesGcmContainer(encrypted, 'wrong-password')).rejects.toThrow(/Decryption failed/);
  });

  it('detects intact and truncated ZIP/PDF headers honestly', () => {
    const truncatedZip = new Uint8Array([0x50, 0x4b, 0x03, 0x04, 0x14, 0x00, 0x00, 0x00]);
    const zipReport = diagnoseFileHeader('broken.zip', truncatedZip);
    expect(zipReport.format).toBe('ZIP');
    expect(zipReport.recoverabilityGrade).toBe('C');
    expect(zipReport.brokenOffsets.length).toBeGreaterThan(0);

    const healthyZip = new Uint8Array([0x50, 0x4b, 0x03, 0x04, 0x14, 0x00, 0x50, 0x4b, 0x05, 0x06, 0x00, 0x00]);
    expect(diagnoseFileHeader('ok.zip', healthyZip).recoverabilityGrade).toBe('A');

    const pdfBytes = new TextEncoder().encode('%PDF-1.5\n1 0 obj\n<<>>\nendobj\n%%EOF\n');
    const pdfReport = diagnoseFileHeader('doc.pdf', pdfBytes);
    expect(pdfReport.format).toBe('PDF');
    expect(pdfReport.recoverabilityGrade).toBe('A');
  });

  it('flags empty and unknown binary payloads', () => {
    expect(diagnoseFileHeader('empty.bin', new Uint8Array()).recoverabilityGrade).toBe('F');
    const unknown = diagnoseFileHeader('mystery.dat', new Uint8Array([0xde, 0xad, 0xbe, 0xef]));
    expect(unknown.format).toBe('UNKNOWN');
    expect(unknown.recoverabilityGrade).toBe('D');
  });
});
