import preview from '../../.storybook/preview';
import CoverExample from './examples/Cover';
import ImageViewer from './index';

const meta = preview.meta({
    title: 'Components/ImageViewer',
    component: ImageViewer,
    args: { open: false, src: '', alt: '' },
});

export const Cover = meta.story({ render: () => <CoverExample /> });
